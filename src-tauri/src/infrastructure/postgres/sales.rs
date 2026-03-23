use std::sync::Mutex;

use chrono::{NaiveDate, NaiveDateTime};
use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::sales::{DebtRecord, PricingRule, SaleRecord};
use crate::domain::port::sales::SalesRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error, map_transaction_error};

pub struct PostgresSalesRepository {
    client: Mutex<Client>,
}

impl PostgresSalesRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL ventes impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl SalesRepository for PostgresSalesRepository {
    fn pricing_rules(&self) -> Result<Vec<PricingRule>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let rows = client
            .query(
                "
                SELECT id, hours, minutes, duration_minutes, price_cents, vat_rate_percent
                FROM cybermanager.cm_connection_pricing
                ORDER BY duration_minutes ASC
                ",
                &[],
            )
            .map_err(|error| map_query_error("pricing rules query", error))?;
        Ok(rows
            .into_iter()
            .map(|row| PricingRule {
                id: row.get::<_, i64>("id") as u64,
                hours: row.get::<_, i32>("hours") as u32,
                minutes: row.get::<_, i32>("minutes") as u32,
                duration_minutes: row.get::<_, i32>("duration_minutes") as u32,
                price_cents: row.get::<_, i64>("price_cents") as u64,
                vat_rate_percent: row.get::<_, i32>("vat_rate_percent") as u32,
            })
            .collect())
    }

    fn replace_pricing_rules(&mut self, mut rules: Vec<PricingRule>) -> Result<Vec<PricingRule>, DomainError> {
        rules.sort_by_key(|rule| rule.duration_minutes);
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let mut transaction = client
            .transaction()
            .map_err(|error| map_transaction_error("pricing transaction", error))?;
        transaction
            .execute("DELETE FROM cybermanager.cm_connection_pricing", &[])
            .map_err(|error| map_query_error("delete pricing", error))?;
        for rule in &rules {
            transaction
                .execute(
                    "
                    INSERT INTO cybermanager.cm_connection_pricing
                        (id, hours, minutes, duration_minutes, price_cents, vat_rate_percent)
                    VALUES ($1, $2, $3, $4, $5, $6)
                    ",
                    &[
                        &(rule.id as i64),
                        &(rule.hours as i32),
                        &(rule.minutes as i32),
                        &(rule.duration_minutes as i32),
                        &(rule.price_cents as i64),
                        &(rule.vat_rate_percent as i32),
                    ],
                )
                .map_err(|error| map_query_error("insert pricing", error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_transaction_error("commit pricing", error))?;
        Ok(rules)
    }

    fn sales_of_day(&self, date: Option<&str>, term: Option<&str>, sale_type: Option<&str>) -> Result<Vec<SaleRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let date = date
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .unwrap_or_else(|| chrono::Local::now().date_naive());
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let sale_type = sale_type.map(|value| value.trim().to_uppercase()).filter(|value| !value.is_empty());

        let rows = client
            .query(
                "
                SELECT id, session_id, customer_name, sale_type, label, quantity, amount_cents, created_on, debt_created
                FROM cybermanager.cm_sales
                WHERE created_on = $1
                  AND ($2::text IS NULL OR LOWER(customer_name) LIKE '%' || $2 || '%' OR LOWER(label) LIKE '%' || $2 || '%')
                  AND ($3::text IS NULL OR sale_type = $3)
                ORDER BY id ASC
                ",
                &[&date, &term, &sale_type],
            )
            .map_err(|error| map_query_error("sales of day query", error))?;
        Ok(rows
            .into_iter()
            .map(|row| SaleRecord {
                id: row.get::<_, i64>("id") as u64,
                session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
                customer_name: row.get("customer_name"),
                sale_type: row.get("sale_type"),
                label: row.get("label"),
                quantity: row.get::<_, i32>("quantity") as u32,
                amount_cents: row.get::<_, i64>("amount_cents") as u64,
                created_at: row.get::<_, NaiveDate>("created_on").format("%Y-%m-%d").to_string(),
                debt_created: row.get("debt_created"),
            })
            .collect())
    }

    fn add_sale(&mut self, sale: SaleRecord) -> Result<SaleRecord, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let created_on = NaiveDate::parse_from_str(&sale.created_at, "%Y-%m-%d")
            .unwrap_or_else(|_| chrono::Local::now().date_naive());
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_sales
                    (id, session_id, customer_name, sale_type, label, quantity, amount_cents, created_on, debt_created)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                ",
                &[
                    &(sale.id as i64),
                    &sale.session_id.map(|value| value as i64),
                    &sale.customer_name,
                    &sale.sale_type,
                    &sale.label,
                    &(sale.quantity as i32),
                    &(sale.amount_cents as i64),
                    &created_on,
                    &sale.debt_created,
                ],
            )
            .map_err(|error| map_query_error("insert sale", error))?;
        Ok(sale)
    }

    fn find_sale_by_id(&self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        Ok(client
            .query_opt(
                "
                SELECT id, session_id, customer_name, sale_type, label, quantity, amount_cents, created_on, debt_created
                FROM cybermanager.cm_sales
                WHERE id = $1
                ",
                &[&(sale_id as i64)],
            )
            .map_err(|error| map_query_error("find sale by id query", error))?
            .map(|row| SaleRecord {
                id: row.get::<_, i64>("id") as u64,
                session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
                customer_name: row.get("customer_name"),
                sale_type: row.get("sale_type"),
                label: row.get("label"),
                quantity: row.get::<_, i32>("quantity") as u32,
                amount_cents: row.get::<_, i64>("amount_cents") as u64,
                created_at: row.get::<_, NaiveDate>("created_on").format("%Y-%m-%d").to_string(),
                debt_created: row.get("debt_created"),
            }))
    }

    fn delete_sale(&mut self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError> {
        let sale = match self.find_sale_by_id(sale_id)? {
            Some(sale) => sale,
            None => return Ok(None),
        };
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        client
            .execute("DELETE FROM cybermanager.cm_sales WHERE id = $1", &[&(sale_id as i64)])
            .map_err(|error| map_query_error("delete sale", error))?;
        Ok(Some(sale))
    }

    fn update_sale_debt_state(&mut self, sale_id: u64, debt_created: bool) -> Result<Option<SaleRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let row = client
            .query_opt(
                "
                UPDATE cybermanager.cm_sales
                SET debt_created = $2
                WHERE id = $1
                RETURNING id, session_id, customer_name, sale_type, label, quantity, amount_cents, created_on, debt_created
                ",
                &[&(sale_id as i64), &debt_created],
            )
            .map_err(|error| map_query_error("update sale debt state", error))?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(SaleRecord {
            id: row.get::<_, i64>("id") as u64,
            session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
            customer_name: row.get("customer_name"),
            sale_type: row.get("sale_type"),
            label: row.get("label"),
            quantity: row.get::<_, i32>("quantity") as u32,
            amount_cents: row.get::<_, i64>("amount_cents") as u64,
            created_at: row.get::<_, NaiveDate>("created_on").format("%Y-%m-%d").to_string(),
            debt_created: row.get("debt_created"),
        }))
    }

    fn next_sale_id(&mut self) -> Result<u64, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_sales", &[])
            .map_err(|error| map_query_error("next sale id", error))?;
        Ok(row.get::<_, i64>("next_id") as u64)
    }

    fn open_debts(&self, term: Option<&str>) -> Result<Vec<DebtRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let rows = client
            .query(
                "
                SELECT id, sale_id, session_id, customer_name, label, amount_cents, created_at, status
                FROM cybermanager.cm_customer_debts
                WHERE status = 'OPEN'
                  AND ($1::text IS NULL OR LOWER(customer_name) LIKE '%' || $1 || '%' OR LOWER(label) LIKE '%' || $1 || '%')
                ORDER BY created_at DESC, id DESC
                ",
                &[&term],
            )
            .map_err(|error| map_query_error("open debts query", error))?;
        Ok(rows
            .into_iter()
            .map(|row| DebtRecord {
                id: row.get::<_, i64>("id") as u64,
                sale_id: row.get::<_, Option<i64>>("sale_id").map(|value| value as u64),
                session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
                customer_name: row.get("customer_name"),
                label: row.get("label"),
                amount_cents: row.get::<_, i64>("amount_cents") as u64,
                created_at: row.get::<_, NaiveDateTime>("created_at").format("%d/%m/%Y %H:%M").to_string(),
                status: row.get("status"),
            })
            .collect())
    }

    fn debts_of_period(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        term: Option<&str>,
    ) -> Result<Vec<DebtRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let date_from = date_from
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .unwrap_or_else(|| chrono::Local::now().date_naive());
        let date_to = date_to
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .unwrap_or_else(|| date_from.succ_opt().unwrap_or(date_from));
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());

        let rows = client
            .query(
                "
                SELECT id, sale_id, session_id, customer_name, label, amount_cents, created_at, status
                FROM cybermanager.cm_customer_debts
                WHERE created_at >= $1::date
                  AND created_at < $2::date
                  AND ($3::text IS NULL OR LOWER(customer_name) LIKE '%' || $3 || '%' OR LOWER(label) LIKE '%' || $3 || '%')
                ORDER BY created_at DESC, id DESC
                ",
                &[&date_from, &date_to, &term],
            )
            .map_err(|error| map_query_error("debts of period query", error))?;
        Ok(rows
            .into_iter()
            .map(|row| DebtRecord {
                id: row.get::<_, i64>("id") as u64,
                sale_id: row.get::<_, Option<i64>>("sale_id").map(|value| value as u64),
                session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
                customer_name: row.get("customer_name"),
                label: row.get("label"),
                amount_cents: row.get::<_, i64>("amount_cents") as u64,
                created_at: row.get::<_, NaiveDateTime>("created_at").format("%d/%m/%Y %H:%M").to_string(),
                status: row.get("status"),
            })
            .collect())
    }

    fn settle_debt(&mut self, debt_id: u64) -> Result<Option<DebtRecord>, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let row = client
            .query_opt(
                "
                UPDATE cybermanager.cm_customer_debts
                SET status = 'SETTLED'
                WHERE id = $1
                RETURNING id, sale_id, session_id, customer_name, label, amount_cents, created_at, status
                ",
                &[&(debt_id as i64)],
            )
            .map_err(|error| map_query_error("settle debt query", error))?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(DebtRecord {
            id: row.get::<_, i64>("id") as u64,
            sale_id: row.get::<_, Option<i64>>("sale_id").map(|value| value as u64),
            session_id: row.get::<_, Option<i64>>("session_id").map(|value| value as u64),
            customer_name: row.get("customer_name"),
            label: row.get("label"),
            amount_cents: row.get::<_, i64>("amount_cents") as u64,
            created_at: row.get::<_, NaiveDateTime>("created_at").format("%d/%m/%Y %H:%M").to_string(),
            status: row.get("status"),
        }))
    }

    fn add_debt(&mut self, debt: DebtRecord) -> Result<DebtRecord, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let created_at = NaiveDateTime::parse_from_str(&debt.created_at, "%d/%m/%Y %H:%M:%S")
            .or_else(|_| NaiveDateTime::parse_from_str(&debt.created_at, "%d/%m/%Y %H:%M"))
            .unwrap_or_else(|_| chrono::Local::now().naive_local());
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_customer_debts
                    (id, sale_id, session_id, customer_name, label, amount_cents, created_at, status)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                ",
                &[
                    &(debt.id as i64),
                    &debt.sale_id.map(|value| value as i64),
                    &debt.session_id.map(|value| value as i64),
                    &debt.customer_name,
                    &debt.label,
                    &(debt.amount_cents as i64),
                    &created_at,
                    &debt.status,
                ],
            )
            .map_err(|error| map_query_error("insert debt", error))?;
        Ok(debt)
    }

    fn remove_open_debt_for_sale(&mut self, sale_id: u64) -> Result<Option<DebtRecord>, DomainError> {
        let existing = self
            .open_debts(None)?
            .into_iter()
            .find(|debt| debt.sale_id == Some(sale_id));
        let Some(existing) = existing else {
            return Ok(None);
        };
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        client
            .execute(
                "DELETE FROM cybermanager.cm_customer_debts WHERE sale_id = $1 AND status = 'OPEN'",
                &[&(sale_id as i64)],
            )
            .map_err(|error| map_query_error("delete open debt for sale", error))?;
        Ok(Some(existing))
    }

    fn next_debt_id(&mut self) -> Result<u64, DomainError> {
        let mut client = lock_client(&self.client, "postgres sales client lock")?;
        let row = client
            .query_one(
                "SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_customer_debts",
                &[],
            )
            .map_err(|error| map_query_error("next debt id", error))?;
        Ok(row.get::<_, i64>("next_id") as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::PostgresSalesRepository;
    use crate::infrastructure::configuration::AppConfig;
    use crate::domain::model::sales::SaleRecord;
    use crate::domain::port::sales::SalesRepository;
    use postgres::{Client, NoTls};

    #[test]
    fn persists_sale_and_debt_roundtrip_in_postgres() {
        let database_url = AppConfig::from_environment()
            .database_url
            .expect("database url");
        let mut repository = PostgresSalesRepository::new(&database_url).expect("postgres repo");
        let sale = SaleRecord {
            id: repository.next_sale_id().expect("next sale id"),
            session_id: None,
            customer_name: "Client vente pg".to_string(),
            sale_type: "PRODUCT".to_string(),
            label: "Produit test".to_string(),
            quantity: 1,
            amount_cents: 333,
            created_at: chrono::Local::now().format("%Y-%m-%d").to_string(),
            debt_created: false,
        };
        let sale_id = sale.id;

        repository.add_sale(sale).expect("add sale");
        let loaded = repository
            .sales_of_day(Some(&chrono::Local::now().format("%Y-%m-%d").to_string()), Some("Client vente pg"), None)
            .expect("sales of day");
        assert!(loaded.iter().any(|entry| entry.id == sale_id));

        let toggled = repository
            .update_sale_debt_state(sale_id, true)
            .expect("update debt state")
            .expect("toggle debt");
        assert!(toggled.debt_created);

        let mut client = Client::connect(&database_url, NoTls).expect("cleanup client");
        client
            .execute(
                "DELETE FROM cybermanager.cm_customer_debts WHERE sale_id = $1",
                &[&(sale_id as i64)],
            )
            .expect("cleanup debts");
        client
            .execute(
                "DELETE FROM cybermanager.cm_sales WHERE id = $1",
                &[&(sale_id as i64)],
            )
            .expect("cleanup sale");
    }
}

use std::sync::Mutex;

use chrono::NaiveDateTime;
use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::customers::{
    Customer, CustomerDebt, CustomerId, CustomerPurchase, CustomerSessionComment, CustomerType,
};
use crate::domain::port::customers::CustomerRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error};

pub struct PostgresCustomerRepository {
    client: Mutex<Client>,
}

impl PostgresCustomerRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL clients impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl CustomerRepository for PostgresCustomerRepository {
    fn next_id(&mut self) -> Result<CustomerId, DomainError> {
        let mut client = lock_client(&self.client, "postgres customers client lock")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_customers", &[])
            .map_err(|error| map_query_error("next customer id", error))?;
        Ok(CustomerId(row.get::<_, i64>("next_id") as u64))
    }

    fn save(&mut self, customer: Customer) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres customers client lock")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_customers
                    (id, full_name, email, phone, customer_type, status, current_subscription_name, remaining_minutes, archived_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NULL)
                ON CONFLICT (id) DO UPDATE
                SET full_name = EXCLUDED.full_name,
                    email = EXCLUDED.email,
                    phone = EXCLUDED.phone,
                    customer_type = EXCLUDED.customer_type,
                    status = EXCLUDED.status,
                    current_subscription_name = EXCLUDED.current_subscription_name,
                    remaining_minutes = EXCLUDED.remaining_minutes
                ",
                &[
                    &(customer.id().0 as i64),
                    &customer.full_name(),
                    &customer.email().map(str::to_string),
                    &customer.phone().map(str::to_string),
                    &customer.customer_type().as_str(),
                    &customer.status().as_str(),
                    &customer.current_subscription_name().map(str::to_string),
                    &customer.remaining_minutes(),
                ],
            )
            .map_err(|error| map_query_error("save customer", error))?;
        Ok(())
    }

    fn find_by_id(&self, id: CustomerId) -> Result<Option<Customer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres customers client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, full_name, email, phone, customer_type, current_subscription_name, remaining_minutes
                FROM cybermanager.cm_customers
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find customer by id", error))?;
        row.map(|row| map_customer_row(&mut client, row)).transpose()
    }

    fn find_by_name(&self, full_name: &str) -> Result<Option<Customer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres customers client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, full_name, email, phone, customer_type, current_subscription_name, remaining_minutes
                FROM cybermanager.cm_customers
                WHERE LOWER(full_name) = LOWER($1)
                ",
                &[&full_name],
            )
            .map_err(|error| map_query_error("find customer by name", error))?;
        row.map(|row| map_customer_row(&mut client, row)).transpose()
    }

    fn search(&self, term: Option<&str>, customer_type: Option<CustomerType>) -> Result<Vec<Customer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres customers client lock")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let customer_type = customer_type.map(|value| value.as_str().to_string());
        let rows = client
            .query(
                "
                SELECT id, full_name, email, phone, customer_type, current_subscription_name, remaining_minutes
                FROM cybermanager.cm_customers
                WHERE ($1::text IS NULL OR LOWER(full_name) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR customer_type = $2)
                ORDER BY full_name ASC
                ",
                &[&term, &customer_type],
            )
            .map_err(|error| map_query_error("search customers", error))?;

        rows.into_iter()
            .map(|row| map_customer_row(&mut client, row))
            .collect()
    }
}

fn map_customer_row(client: &mut Client, row: postgres::Row) -> Result<Customer, DomainError> {
    let id = row.get::<_, i64>("id") as u64;
    let full_name = row.get::<_, String>("full_name");
    let email = row.get::<_, Option<String>>("email");
    let phone = row.get::<_, Option<String>>("phone");
    let customer_type = CustomerType::parse(&row.get::<_, String>("customer_type"))
        .map_err(|error| DomainError::validation(error.to_string()))?;
    let remaining_minutes = row.get::<_, i32>("remaining_minutes");

    let purchases = client
        .query(
            "
            SELECT label, amount_cents, created_on
            FROM cybermanager.cm_sales
            WHERE LOWER(customer_name) = LOWER($1)
            ORDER BY id DESC
            ",
            &[&full_name],
        )
        .map_err(|error| map_query_error("customer purchases query", error))?
        .into_iter()
        .map(|entry| {
            CustomerPurchase::new(
                entry.get::<_, String>("label"),
                entry.get::<_, i64>("amount_cents") as u64,
                entry.get::<_, chrono::NaiveDate>("created_on").format("%d/%m/%Y").to_string(),
            )
        })
        .collect();

    let debts = client
        .query(
            "
            SELECT label, amount_cents, created_at
            FROM cybermanager.cm_customer_debts
            WHERE LOWER(customer_name) = LOWER($1) AND status = 'OPEN'
            ORDER BY created_at DESC
            ",
            &[&full_name],
        )
        .map_err(|error| map_query_error("customer debts query", error))?
        .into_iter()
        .map(|entry| {
            CustomerDebt::new(
                entry.get::<_, String>("label"),
                entry.get::<_, i64>("amount_cents") as u64,
                entry
                    .get::<_, NaiveDateTime>("created_at")
                    .format("%d/%m/%Y %H:%M")
                    .to_string(),
            )
        })
        .collect();

    let session_comments = client
        .query(
            "
            SELECT started_at, comment
            FROM cybermanager.cm_sessions
            WHERE LOWER(customer_name) = LOWER($1)
              AND comment IS NOT NULL
              AND BTRIM(comment) <> ''
            ORDER BY started_at DESC
            ",
            &[&full_name],
        )
        .map_err(|error| map_query_error("customer session comments query", error))?
        .into_iter()
        .map(|entry| {
            CustomerSessionComment::new(
                entry
                    .get::<_, NaiveDateTime>("started_at")
                    .format("%d/%m/%Y %H:%M")
                    .to_string(),
                entry.get::<_, String>("comment"),
            )
        })
        .collect();

    Ok(
        Customer::create(
            CustomerId(id),
            full_name,
            email,
            phone,
            customer_type,
            None,
            remaining_minutes,
        )
        .map_err(|error| DomainError::validation(error.to_string()))?
        .with_commercial_snapshot(purchases, debts, session_comments),
    )
}

#[cfg(test)]
mod tests {
    use super::PostgresCustomerRepository;
    use crate::infrastructure::configuration::AppConfig;
    use crate::domain::model::customers::{Customer, CustomerType};
    use crate::domain::port::customers::CustomerRepository;
    use postgres::{Client, NoTls};

    #[test]
    fn persists_customer_roundtrip_in_postgres() {
        let database_url = AppConfig::from_environment()
            .database_url
            .expect("database url");
        let mut repository = PostgresCustomerRepository::new(&database_url).expect("postgres repo");
        let customer = Customer::create(
            repository.next_id().expect("next customer id"),
            "Client test pg",
            None,
            None,
            CustomerType::WalkIn,
            None,
            0,
        )
        .expect("customer");
        let id = customer.id();

        repository.save(customer).expect("save customer");
        let loaded = repository.find_by_id(id).expect("query customer").expect("stored customer");

        assert_eq!(loaded.full_name(), "Client test pg");
        assert_eq!(loaded.customer_type(), CustomerType::WalkIn);

        let mut client = Client::connect(&database_url, NoTls).expect("cleanup client");
        client
            .execute(
                "DELETE FROM cybermanager.cm_customers WHERE id = $1",
                &[&(id.0 as i64)],
            )
            .expect("cleanup customer");
    }
}

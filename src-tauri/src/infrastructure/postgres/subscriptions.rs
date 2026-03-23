use std::sync::Mutex;

use postgres::{Client, NoTls, Row};

use crate::domain::error::DomainError;
use crate::domain::model::subscriptions::{
    SubscriptionOffer, SubscriptionOfferId, SubscriptionOfferStatus,
};
use crate::domain::port::subscriptions::SubscriptionOfferRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error};

pub struct PostgresSubscriptionOfferRepository {
    client: Mutex<Client>,
}

impl PostgresSubscriptionOfferRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL abonnements impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl SubscriptionOfferRepository for PostgresSubscriptionOfferRepository {
    fn next_id(&mut self) -> Result<SubscriptionOfferId, DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        let row = client
            .query_one(
                "SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_subscription_offers",
                &[],
            )
            .map_err(|error| map_query_error("next subscription id query", error))?;
        Ok(SubscriptionOfferId(row.get::<_, i64>("next_id") as u64))
    }

    fn save(&mut self, offer: SubscriptionOffer) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_subscription_offers (id, name, price_cents, included_minutes, vat_rate_percent, status)
                VALUES ($1, $2, $3, $4, $5, $6)
                ON CONFLICT (id) DO UPDATE
                SET name = EXCLUDED.name,
                    price_cents = EXCLUDED.price_cents,
                    included_minutes = EXCLUDED.included_minutes,
                    vat_rate_percent = EXCLUDED.vat_rate_percent,
                    status = EXCLUDED.status
                ",
                &[
                    &(offer.id().0 as i64),
                    &offer.name(),
                    &(offer.price_cents() as i64),
                    &(offer.included_minutes() as i32),
                    &(offer.vat_rate_percent() as i32),
                    &offer.status().as_str(),
                ],
            )
            .map_err(|error| map_query_error("save subscription offer query", error))?;
        Ok(())
    }

    fn find_by_id(&self, id: SubscriptionOfferId) -> Result<Option<SubscriptionOffer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, name, price_cents, included_minutes, vat_rate_percent, status
                FROM cybermanager.cm_subscription_offers
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find subscription by id query", error))?;
        row.map(map_subscription_row).transpose()
    }

    fn find_by_name(&self, name: &str) -> Result<Option<SubscriptionOffer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, name, price_cents, included_minutes, vat_rate_percent, status
                FROM cybermanager.cm_subscription_offers
                WHERE LOWER(name) = LOWER($1)
                ",
                &[&name],
            )
            .map_err(|error| map_query_error("find subscription by name query", error))?;
        row.map(map_subscription_row).transpose()
    }

    fn search(
        &self,
        term: Option<&str>,
        status: Option<SubscriptionOfferStatus>,
    ) -> Result<Vec<SubscriptionOffer>, DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        let term = term.map(|value| value.trim().to_lowercase());
        let status = status.map(|value| value.as_str().to_string());

        let rows = client
            .query(
                "
                SELECT id, name, price_cents, included_minutes, vat_rate_percent, status
                FROM cybermanager.cm_subscription_offers
                WHERE ($1::text IS NULL OR LOWER(name) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR status = $2)
                ORDER BY name ASC
                ",
                &[&term, &status],
            )
            .map_err(|error| map_query_error("search subscription offers query", error))?;
        rows.into_iter().map(map_subscription_row).collect()
    }

    fn delete(&mut self, id: SubscriptionOfferId) -> Result<bool, DomainError> {
        let mut client = lock_client(&self.client, "postgres subscriptions client lock")?;
        let deleted = client
            .execute(
                "DELETE FROM cybermanager.cm_subscription_offers WHERE id = $1",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("delete subscription offer query", error))?;
        Ok(deleted > 0)
    }
}

fn map_subscription_row(row: Row) -> Result<SubscriptionOffer, DomainError> {
    let id = row.get::<_, i64>("id") as u64;
    let name = row.get::<_, String>("name");
    let price_cents = row.get::<_, i64>("price_cents") as u64;
    let included_minutes = row.get::<_, i32>("included_minutes") as u32;
    let vat_rate_percent = row.get::<_, i32>("vat_rate_percent") as u32;
    let status = SubscriptionOfferStatus::parse(&row.get::<_, String>("status"))
        .map_err(|error| DomainError::validation(error.to_string()))?;

    let mut offer =
        SubscriptionOffer::create(
            SubscriptionOfferId(id),
            name,
            price_cents,
            included_minutes,
            vat_rate_percent,
        )
            .map_err(|error| DomainError::validation(error.to_string()))?;
    if status == SubscriptionOfferStatus::Disabled {
        offer.disable();
    }
    Ok(offer)
}

#[cfg(test)]
mod tests {
    use super::PostgresSubscriptionOfferRepository;
    use crate::infrastructure::configuration::AppConfig;
    use crate::domain::model::subscriptions::SubscriptionOffer;
    use crate::domain::port::subscriptions::SubscriptionOfferRepository;
    use crate::infrastructure::postgres::migrations::run_startup_migrations;

    #[test]
    fn persists_subscription_roundtrip_in_postgres() {
        let database_url = AppConfig::from_environment()
            .database_url
            .expect("database url");
        run_startup_migrations(&database_url).expect("run migrations");
        let mut repository =
            PostgresSubscriptionOfferRepository::new(&database_url).expect("postgres repo");
        let offer = SubscriptionOffer::create(
            repository.next_id().expect("next subscription id"),
            "Pack test pg",
            1234,
            90,
            20,
        )
        .expect("offer");
        let id = offer.id();

        repository.save(offer).expect("save offer");
        let loaded = repository.find_by_id(id).expect("query offer").expect("stored offer");

        assert_eq!(loaded.name(), "Pack test pg");
        assert_eq!(loaded.price_cents(), 1234);
        assert_eq!(loaded.included_minutes(), 90);
        assert_eq!(loaded.vat_rate_percent(), 20);

        assert!(repository.delete(id).expect("delete offer"));
    }
}

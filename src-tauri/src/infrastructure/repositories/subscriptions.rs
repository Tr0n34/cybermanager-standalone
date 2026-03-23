use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::domain::error::DomainError;
use crate::domain::model::subscriptions::{
    SubscriptionOffer, SubscriptionOfferId, SubscriptionOfferStatus,
};
use crate::domain::port::subscriptions::SubscriptionOfferRepository;

const SUBSCRIPTIONS_STORE_PATH: &str = "runtime-data/subscriptions.json";

#[derive(Serialize, Deserialize)]
struct StoredSubscriptionOfferRepository {
    next_id: u64,
    offers: Vec<StoredSubscriptionOffer>,
}

#[derive(Serialize, Deserialize)]
struct StoredSubscriptionOffer {
    id: u64,
    name: String,
    price_cents: u64,
    included_minutes: u32,
    #[serde(default = "default_subscription_vat_rate_percent")]
    vat_rate_percent: u32,
    status: String,
}

pub struct InMemorySubscriptionOfferRepository {
    next_id: u64,
    offers: Vec<SubscriptionOffer>,
    store_path: PathBuf,
}

impl Default for InMemorySubscriptionOfferRepository {
    fn default() -> Self {
        let store_path = resolve_store_path(SUBSCRIPTIONS_STORE_PATH);
        if let Some(repository) = load_repository(&store_path) {
            return Self {
                next_id: repository.next_id,
                offers: repository.offers,
                store_path,
            };
        }

        let repository = Self {
            next_id: 1,
            offers: vec![],
            store_path,
        };
        repository.persist();
        repository
    }
}

impl SubscriptionOfferRepository for InMemorySubscriptionOfferRepository {
    fn next_id(&mut self) -> Result<SubscriptionOfferId, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        self.persist();
        Ok(SubscriptionOfferId(id))
    }

    fn save(&mut self, offer: SubscriptionOffer) -> Result<(), DomainError> {
        if let Some(existing) = self
            .offers
            .iter_mut()
            .find(|entry| entry.id() == offer.id())
        {
            *existing = offer;
            self.persist();
            return Ok(());
        }

        self.offers.push(offer);
        self.persist();
        Ok(())
    }

    fn find_by_id(&self, id: SubscriptionOfferId) -> Result<Option<SubscriptionOffer>, DomainError> {
        Ok(self.offers.iter().find(|entry| entry.id() == id).cloned())
    }

    fn find_by_name(&self, name: &str) -> Result<Option<SubscriptionOffer>, DomainError> {
        Ok(self
            .offers
            .iter()
            .find(|entry| entry.name().eq_ignore_ascii_case(name.trim()))
            .cloned())
    }

    fn search(
        &self,
        term: Option<&str>,
        status: Option<SubscriptionOfferStatus>,
    ) -> Result<Vec<SubscriptionOffer>, DomainError> {
        let mut offers = self
            .offers
            .iter()
            .filter(|offer| term.is_none_or(|value| offer.matches_term(value)))
            .filter(|offer| status.is_none_or(|value| offer.status() == value))
            .cloned()
            .collect::<Vec<_>>();
        offers.sort_by(|left, right| left.name().cmp(right.name()));
        Ok(offers)
    }

    fn delete(&mut self, id: SubscriptionOfferId) -> Result<bool, DomainError> {
        let previous_len = self.offers.len();
        self.offers.retain(|offer| offer.id() != id);
        let deleted = previous_len != self.offers.len();
        if deleted {
            self.persist();
        }
        Ok(deleted)
    }
}

impl InMemorySubscriptionOfferRepository {
    fn persist(&self) {
        if let Some(parent) = self.store_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let payload = StoredSubscriptionOfferRepository {
            next_id: self.next_id,
            offers: self.offers.iter().map(StoredSubscriptionOffer::from).collect(),
        };

        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(&self.store_path, json);
        }
    }
}

impl From<&SubscriptionOffer> for StoredSubscriptionOffer {
    fn from(offer: &SubscriptionOffer) -> Self {
        Self {
            id: offer.id().0,
            name: offer.name().to_string(),
            price_cents: offer.price_cents(),
            included_minutes: offer.included_minutes(),
            vat_rate_percent: offer.vat_rate_percent(),
            status: offer.status().as_str().to_string(),
        }
    }
}

fn load_repository(path: &PathBuf) -> Option<InMemorySubscriptionOfferRepository> {
    let content = fs::read_to_string(path).ok()?;
    let stored = serde_json::from_str::<StoredSubscriptionOfferRepository>(&content).ok()?;
    let offers = stored
        .offers
        .into_iter()
        .map(restore_offer)
        .collect::<Option<Vec<_>>>()?;

    Some(InMemorySubscriptionOfferRepository {
        next_id: stored.next_id.max(offers.iter().map(|offer| offer.id().0).max().unwrap_or(0) + 1),
        offers,
        store_path: path.clone(),
    })
}

fn restore_offer(stored: StoredSubscriptionOffer) -> Option<SubscriptionOffer> {
    let mut offer = SubscriptionOffer::create(
        SubscriptionOfferId(stored.id),
        stored.name,
        stored.price_cents,
        stored.included_minutes,
        stored.vat_rate_percent,
    )
    .ok()?;

    match SubscriptionOfferStatus::parse(&stored.status).ok()? {
        SubscriptionOfferStatus::Active => {}
        SubscriptionOfferStatus::Disabled => offer.disable(),
    }

    Some(offer)
}

fn resolve_store_path(relative_path: &str) -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(relative_path)
}

fn default_subscription_vat_rate_percent() -> u32 {
    20
}

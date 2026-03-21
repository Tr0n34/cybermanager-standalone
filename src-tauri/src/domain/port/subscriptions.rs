use crate::domain::error::DomainError;
use crate::domain::model::subscriptions::{
    SubscriptionOffer, SubscriptionOfferId, SubscriptionOfferStatus,
};

pub trait SubscriptionOfferRepository {
    fn next_id(&mut self) -> Result<SubscriptionOfferId, DomainError>;
    fn save(&mut self, offer: SubscriptionOffer) -> Result<(), DomainError>;
    fn find_by_id(&self, id: SubscriptionOfferId) -> Result<Option<SubscriptionOffer>, DomainError>;
    fn find_by_name(&self, name: &str) -> Result<Option<SubscriptionOffer>, DomainError>;
    fn search(
        &self,
        term: Option<&str>,
        status: Option<SubscriptionOfferStatus>,
    ) -> Result<Vec<SubscriptionOffer>, DomainError>;
    fn delete(&mut self, id: SubscriptionOfferId) -> Result<bool, DomainError>;
}

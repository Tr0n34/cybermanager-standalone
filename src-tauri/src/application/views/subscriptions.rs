use crate::domain::model::subscriptions::SubscriptionOffer;

#[derive(Clone, Debug)]
pub struct SubscriptionOfferView {
    pub id: u64,
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
    pub status: String,
}

impl From<SubscriptionOffer> for SubscriptionOfferView {
    fn from(offer: SubscriptionOffer) -> Self {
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

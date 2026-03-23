use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionOfferCommandDto {
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSubscriptionOfferCommandDto {
    pub id: u64,
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSubscriptionOffersQueryDto {
    pub term: Option<String>,
    pub status: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionOfferDto {
    pub id: u64,
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
    pub status: String,
}

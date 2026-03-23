#[derive(Clone, Debug)]
pub struct CreateSubscriptionOfferCommand {
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug)]
pub struct UpdateSubscriptionOfferCommand {
    pub id: u64,
    pub name: String,
    pub price_cents: u64,
    pub included_minutes: u32,
    pub vat_rate_percent: u32,
}

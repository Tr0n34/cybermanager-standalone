#[derive(Clone, Debug)]
pub struct MonitoringSaleEvent {
    pub label: String,
    pub quantity: u32,
    pub price_cents: u64,
    pub created_at: String,
    pub debt_linked: bool,
}

#[derive(Clone, Debug)]
pub struct MonitoringSessionEvent {
    pub started_at: String,
    pub stopped_at: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct MonitoringCustomer {
    pub id: u64,
    pub name: String,
    pub customer_type: String,
    pub remaining_minutes: i32,
    pub consumed_minutes: u32,
    pub purchases_total_cents: u64,
    pub debt_total_cents: u64,
    pub collected_total_cents: u64,
    pub state: String,
}

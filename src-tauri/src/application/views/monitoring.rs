use crate::domain::model::monitoring::{MonitoringCustomer, MonitoringSaleEvent, MonitoringSessionEvent};

#[derive(Clone, Debug)]
pub struct MonitoringCustomerView {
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

#[derive(Clone, Debug)]
pub struct MonitoringSaleEventView {
    pub label: String,
    pub quantity: u32,
    pub price_cents: u64,
    pub created_at: String,
    pub debt_linked: bool,
}

#[derive(Clone, Debug)]
pub struct MonitoringSessionEventView {
    pub started_at: String,
    pub stopped_at: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct MonitoringCustomerDetailView {
    pub sales: Vec<MonitoringSaleEventView>,
    pub sessions: Vec<MonitoringSessionEventView>,
    pub total_collected_cents: u64,
    pub total_debt_created_cents: u64,
}

impl From<MonitoringCustomer> for MonitoringCustomerView {
    fn from(value: MonitoringCustomer) -> Self {
        Self {
            id: value.id,
            name: value.name,
            customer_type: value.customer_type,
            remaining_minutes: value.remaining_minutes,
            consumed_minutes: value.consumed_minutes,
            purchases_total_cents: value.purchases_total_cents,
            debt_total_cents: value.debt_total_cents,
            collected_total_cents: value.collected_total_cents,
            state: value.state,
        }
    }
}

impl From<MonitoringSaleEvent> for MonitoringSaleEventView {
    fn from(value: MonitoringSaleEvent) -> Self {
        Self { label: value.label, quantity: value.quantity, price_cents: value.price_cents, created_at: value.created_at, debt_linked: value.debt_linked }
    }
}

impl From<MonitoringSessionEvent> for MonitoringSessionEventView {
    fn from(value: MonitoringSessionEvent) -> Self {
        Self { started_at: value.started_at, stopped_at: value.stopped_at, label: value.label }
    }
}

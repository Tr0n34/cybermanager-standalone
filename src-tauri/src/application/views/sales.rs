use crate::domain::model::sales::{DebtRecord, PricingRule, SaleRecord};

#[derive(Clone, Debug)]
pub struct PricingRuleView {
    pub id: u64,
    pub hours: u32,
    pub minutes: u32,
    pub duration_minutes: u32,
    pub price_cents: u64,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug)]
pub struct SaleView {
    pub id: u64,
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub sale_type: String,
    pub label: String,
    pub quantity: u32,
    pub amount_cents: u64,
    pub created_at: String,
    pub debt_created: bool,
}

#[derive(Clone, Debug)]
pub struct DebtView {
    pub id: u64,
    pub sale_id: Option<u64>,
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub label: String,
    pub amount_cents: u64,
    pub created_at: String,
    pub status: String,
}

impl From<PricingRule> for PricingRuleView {
    fn from(value: PricingRule) -> Self {
        Self { id: value.id, hours: value.hours, minutes: value.minutes, duration_minutes: value.duration_minutes, price_cents: value.price_cents, vat_rate_percent: value.vat_rate_percent }
    }
}

impl From<SaleRecord> for SaleView {
    fn from(value: SaleRecord) -> Self {
        Self { id: value.id, session_id: value.session_id, customer_name: value.customer_name, sale_type: value.sale_type, label: value.label, quantity: value.quantity, amount_cents: value.amount_cents, created_at: value.created_at, debt_created: value.debt_created }
    }
}

impl From<DebtRecord> for DebtView {
    fn from(value: DebtRecord) -> Self {
        Self { id: value.id, sale_id: value.sale_id, session_id: value.session_id, customer_name: value.customer_name, label: value.label, amount_cents: value.amount_cents, created_at: value.created_at, status: value.status }
    }
}

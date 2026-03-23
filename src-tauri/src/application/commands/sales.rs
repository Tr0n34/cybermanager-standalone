#[derive(Clone, Debug)]
pub struct CreateSaleCommand {
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub sale_type: String,
    pub label: String,
    pub quantity: u32,
    pub amount_cents: u64,
    pub create_debt: bool,
}

#[derive(Clone, Debug)]
pub struct ToggleSaleDebtCommand {
    pub sale_id: u64,
    pub create_debt: bool,
}

#[derive(Clone, Debug)]
pub struct DeleteSaleCommand {
    pub sale_id: u64,
}

#[derive(Clone, Debug)]
pub struct MergeSaleLinesCommand {
    pub source_sale_id: u64,
    pub target_sale_id: u64,
}

#[derive(Clone, Debug)]
pub struct PricingRuleInput {
    pub id: u64,
    pub hours: u32,
    pub minutes: u32,
    pub duration_minutes: u32,
    pub price_cents: u64,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug)]
pub struct ReplacePricingCommand {
    pub rules: Vec<PricingRuleInput>,
}

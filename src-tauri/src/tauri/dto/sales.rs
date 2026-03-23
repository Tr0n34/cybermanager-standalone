use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSalesQueryDto {
    pub date: Option<String>,
    pub term: Option<String>,
    pub sale_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchDebtsQueryDto {
    pub term: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSaleCommandDto {
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub sale_type: String,
    pub label: String,
    pub quantity: u32,
    pub amount_cents: u64,
    pub create_debt: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggleSaleDebtCommandDto {
    pub sale_id: u64,
    pub create_debt: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSaleCommandDto {
    pub sale_id: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeSaleLinesCommandDto {
    pub source_sale_id: u64,
    pub target_sale_id: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PricingRuleDto {
    pub id: u64,
    pub hours: u32,
    pub minutes: u32,
    pub duration_minutes: u32,
    pub price_cents: u64,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplacePricingCommandDto {
    pub rules: Vec<PricingRuleDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleDto {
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

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebtDto {
    pub id: u64,
    pub sale_id: Option<u64>,
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub label: String,
    pub amount_cents: u64,
    pub created_at: String,
    pub status: String,
}

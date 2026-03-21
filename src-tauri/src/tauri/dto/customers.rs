use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomerCommandDto {
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub subscription_offer_id: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCustomerCommandDto {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub subscription_offer_id: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchCustomersQueryDto {
    pub term: Option<String>,
    pub customer_type: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerPurchaseDto {
    pub label: String,
    pub amount_cents: u64,
    pub occurred_at: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerDebtDto {
    pub label: String,
    pub amount_cents: u64,
    pub occurred_at: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerSessionCommentDto {
    pub occurred_at: String,
    pub comment: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerSummaryDto {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub status: String,
    pub current_subscription_name: Option<String>,
    pub remaining_minutes: i32,
    pub open_debt_cents: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerDetailsDto {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub status: String,
    pub current_subscription_name: Option<String>,
    pub remaining_minutes: i32,
    pub open_debt_cents: u64,
    pub purchase_history: Vec<CustomerPurchaseDto>,
    pub open_debts: Vec<CustomerDebtDto>,
    pub session_comments: Vec<CustomerSessionCommentDto>,
}

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMonitoringCustomersQueryDto {
    pub term: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringCustomerDto {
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

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringSaleEventDto {
    pub label: String,
    pub quantity: u32,
    pub price_cents: u64,
    pub created_at: String,
    pub debt_linked: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringSessionEventDto {
    pub started_at: String,
    pub stopped_at: String,
    pub label: String,
    pub comment: String,
    pub sales: Vec<MonitoringSaleEventDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringCustomerDetailDto {
    pub sales: Vec<MonitoringSaleEventDto>,
    pub sessions: Vec<MonitoringSessionEventDto>,
    pub total_collected_cents: u64,
    pub total_debt_created_cents: u64,
}

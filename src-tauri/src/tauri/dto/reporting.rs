use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchReportingCustomersQueryDto {
    #[serde(rename = "startDate")]
    pub _start_date: Option<String>,
    #[serde(rename = "endDate")]
    pub _end_date: Option<String>,
    pub term: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchWorkstationOccupancyQueryDto {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub open_hours_per_day: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportingCustomerDto {
    pub id: u64,
    pub name: String,
    pub customer_type: String,
    pub total_minutes: u32,
    pub sales_total_cents: u64,
    pub debt_total_cents: u64,
    pub collected_total_cents: u64,
    pub state: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportingCustomerDetailDto {
    pub sales: Vec<crate::tauri::dto::monitoring::MonitoringSaleEventDto>,
    pub sessions: Vec<crate::tauri::dto::monitoring::MonitoringSessionEventDto>,
    pub total_collected_cents: u64,
    pub total_debt_created_cents: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkstationOccupancyItemDto {
    pub workstation_id: u64,
    pub workstation_name: String,
    pub occupied_seconds: u64,
    pub occupied_hours: f64,
    pub occupancy_rate_percent: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkstationOccupancyDto {
    pub start_date: String,
    pub end_date: String,
    pub days_count: u32,
    pub open_hours_per_day: f64,
    pub total_occupied_seconds: u64,
    pub total_occupied_hours: f64,
    pub total_occupancy_rate_percent: f64,
    pub items: Vec<WorkstationOccupancyItemDto>,
}

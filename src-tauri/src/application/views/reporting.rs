use crate::domain::model::reporting::ReportingCustomer;
use crate::application::views::monitoring::{MonitoringSaleEventView, MonitoringSessionEventView};

#[derive(Clone, Debug)]
pub struct ReportingCustomerView {
    pub id: u64,
    pub name: String,
    pub customer_type: String,
    pub total_minutes: u32,
    pub sales_total_cents: u64,
    pub debt_total_cents: u64,
    pub collected_total_cents: u64,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct ReportingCustomerDetailView {
    pub sales: Vec<MonitoringSaleEventView>,
    pub sessions: Vec<MonitoringSessionEventView>,
    pub total_collected_cents: u64,
    pub total_debt_created_cents: u64,
}

#[derive(Clone, Debug)]
pub struct WorkstationOccupancyItemView {
    pub workstation_id: u64,
    pub workstation_name: String,
    pub occupied_seconds: u64,
    pub occupied_hours: f64,
    pub occupancy_rate_percent: f64,
}

#[derive(Clone, Debug)]
pub struct WorkstationOccupancyView {
    pub start_date: String,
    pub end_date: String,
    pub days_count: u32,
    pub open_hours_per_day: f64,
    pub total_occupied_seconds: u64,
    pub total_occupied_hours: f64,
    pub total_occupancy_rate_percent: f64,
    pub items: Vec<WorkstationOccupancyItemView>,
}

impl From<ReportingCustomer> for ReportingCustomerView {
    fn from(value: ReportingCustomer) -> Self {
        Self { id: value.id, name: value.name, customer_type: value.customer_type, total_minutes: value.total_minutes, sales_total_cents: value.sales_total_cents, debt_total_cents: value.debt_total_cents, collected_total_cents: value.collected_total_cents, state: value.state }
    }
}

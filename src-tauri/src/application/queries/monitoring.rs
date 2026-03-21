#[derive(Clone, Debug)]
pub struct SearchMonitoringCustomersQuery {
    pub term: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SearchReportingCustomersQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub term: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SearchWorkstationOccupancyQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub open_hours_per_day: f64,
}

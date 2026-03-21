use crate::domain::model::monitoring::{MonitoringSaleEvent, MonitoringSessionEvent};
use crate::domain::model::reporting::ReportingCustomer;
use crate::domain::port::reporting::ReportingRepository;

pub struct InMemoryReportingRepository;

impl Default for InMemoryReportingRepository {
    fn default() -> Self {
        Self
    }
}

impl ReportingRepository for InMemoryReportingRepository {
    fn customers(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
        term: Option<&str>,
    ) -> Vec<ReportingCustomer> {
        let _ = (start_date, end_date, term);
        vec![]
    }

    fn customer_detail(
        &self,
        customer_id: u64,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Option<(Vec<MonitoringSaleEvent>, Vec<MonitoringSessionEvent>, u64, u64)> {
        let _ = (customer_id, start_date, end_date);
        None
    }
}

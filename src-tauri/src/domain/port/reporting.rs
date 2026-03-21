use crate::domain::model::monitoring::{MonitoringSaleEvent, MonitoringSessionEvent};
use crate::domain::model::reporting::ReportingCustomer;

pub trait ReportingRepository {
    fn customers(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
        term: Option<&str>,
    ) -> Vec<ReportingCustomer>;
    fn customer_detail(
        &self,
        customer_id: u64,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Option<(Vec<MonitoringSaleEvent>, Vec<MonitoringSessionEvent>, u64, u64)>;
}

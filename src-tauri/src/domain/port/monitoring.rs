use crate::domain::model::monitoring::{MonitoringCustomer, MonitoringSaleEvent, MonitoringSessionEvent};

pub trait MonitoringRepository {
    fn customers(
        &self,
        term: Option<&str>,
        state: Option<&str>,
        debt_only: bool,
    ) -> Vec<MonitoringCustomer>;
    fn customer_detail(&self, customer_id: u64) -> Option<(Vec<MonitoringSaleEvent>, Vec<MonitoringSessionEvent>, u64, u64)>;
}

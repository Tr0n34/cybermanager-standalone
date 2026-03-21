use crate::domain::model::monitoring::{MonitoringCustomer, MonitoringSaleEvent, MonitoringSessionEvent};
use crate::domain::port::monitoring::MonitoringRepository;

pub struct InMemoryMonitoringRepository;

impl Default for InMemoryMonitoringRepository {
    fn default() -> Self {
        Self
    }
}

impl MonitoringRepository for InMemoryMonitoringRepository {
    fn customers(
        &self,
        term: Option<&str>,
        state: Option<&str>,
        debt_only: bool,
    ) -> Vec<MonitoringCustomer> {
        let _ = (term, state, debt_only);
        vec![]
    }

    fn customer_detail(
        &self,
        customer_id: u64,
    ) -> Option<(Vec<MonitoringSaleEvent>, Vec<MonitoringSessionEvent>, u64, u64)> {
        let _ = customer_id;
        None
    }
}

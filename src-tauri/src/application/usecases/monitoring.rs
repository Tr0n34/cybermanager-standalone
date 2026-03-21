use crate::application::queries::monitoring::SearchMonitoringCustomersQuery;
use crate::application::views::monitoring::{
    MonitoringCustomerDetailView, MonitoringCustomerView, MonitoringSaleEventView,
    MonitoringSessionEventView,
};
use crate::domain::port::monitoring::MonitoringRepository;

pub struct SearchMonitoringCustomersUseCase;
pub struct GetMonitoringCustomerDetailUseCase;

impl SearchMonitoringCustomersUseCase {
    pub fn execute(
        repository: &impl MonitoringRepository,
        query: SearchMonitoringCustomersQuery,
    ) -> Vec<MonitoringCustomerView> {
        repository
            .customers(query.term.as_deref(), None, false)
            .into_iter()
            .map(MonitoringCustomerView::from)
            .collect()
    }
}

impl GetMonitoringCustomerDetailUseCase {
    pub fn execute(
        repository: &impl MonitoringRepository,
        customer_id: u64,
    ) -> Option<MonitoringCustomerDetailView> {
        repository.customer_detail(customer_id).map(|(sales, sessions, collected, debt)| {
            MonitoringCustomerDetailView {
                sales: sales.into_iter().map(MonitoringSaleEventView::from).collect(),
                sessions: sessions
                    .into_iter()
                    .map(MonitoringSessionEventView::from)
                    .collect(),
                total_collected_cents: collected,
                total_debt_created_cents: debt,
            }
        })
    }
}

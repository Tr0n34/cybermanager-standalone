use crate::application::queries::monitoring::SearchMonitoringCustomersQuery;
use crate::application::views::monitoring::{
    MonitoringCustomerDetailView, MonitoringCustomerView, MonitoringSaleEventView,
    MonitoringSessionEventView,
};
use crate::tauri::dto::monitoring::{
    MonitoringCustomerDetailDto, MonitoringCustomerDto, MonitoringSaleEventDto,
    MonitoringSessionEventDto, SearchMonitoringCustomersQueryDto,
};

pub fn to_search_monitoring_customers_query(
    dto: SearchMonitoringCustomersQueryDto,
) -> SearchMonitoringCustomersQuery {
    SearchMonitoringCustomersQuery {
        term: dto.term,
        start_date: dto.start_date,
        end_date: dto.end_date,
    }
}

pub fn to_monitoring_customer_dto(view: MonitoringCustomerView) -> MonitoringCustomerDto {
    MonitoringCustomerDto {
        id: view.id,
        name: view.name,
        customer_type: view.customer_type,
        remaining_minutes: view.remaining_minutes,
        consumed_minutes: view.consumed_minutes,
        purchases_total_cents: view.purchases_total_cents,
        debt_total_cents: view.debt_total_cents,
        collected_total_cents: view.collected_total_cents,
        state: view.state,
    }
}

fn to_sale_event_dto(view: MonitoringSaleEventView) -> MonitoringSaleEventDto {
    MonitoringSaleEventDto {
        label: view.label,
        quantity: view.quantity,
        price_cents: view.price_cents,
        created_at: view.created_at,
        debt_linked: view.debt_linked,
    }
}

fn to_session_event_dto(view: MonitoringSessionEventView) -> MonitoringSessionEventDto {
    MonitoringSessionEventDto {
        started_at: view.started_at,
        stopped_at: view.stopped_at,
        label: view.label,
        comment: String::new(),
        sales: vec![],
    }
}

pub fn to_monitoring_customer_detail_dto(view: MonitoringCustomerDetailView) -> MonitoringCustomerDetailDto {
    MonitoringCustomerDetailDto {
        sales: view.sales.into_iter().map(to_sale_event_dto).collect(),
        sessions: view.sessions.into_iter().map(to_session_event_dto).collect(),
        total_collected_cents: view.total_collected_cents,
        total_debt_created_cents: view.total_debt_created_cents,
    }
}

use crate::application::queries::reporting::{SearchReportingCustomersQuery, SearchWorkstationOccupancyQuery};
use crate::application::views::reporting::{
    ReportingCustomerDetailView, ReportingCustomerView, WorkstationOccupancyItemView,
    WorkstationOccupancyView,
};
use crate::tauri::dto::monitoring::{MonitoringSaleEventDto, MonitoringSessionEventDto};
use crate::tauri::dto::reporting::{
    ReportingCustomerDetailDto, ReportingCustomerDto, SearchReportingCustomersQueryDto,
    SearchWorkstationOccupancyQueryDto, WorkstationOccupancyDto, WorkstationOccupancyItemDto,
};

pub fn to_search_reporting_customers_query(
    dto: SearchReportingCustomersQueryDto,
) -> SearchReportingCustomersQuery {
    SearchReportingCustomersQuery {
        start_date: dto._start_date,
        end_date: dto._end_date,
        term: dto.term,
    }
}

pub fn to_search_workstation_occupancy_query(
    dto: SearchWorkstationOccupancyQueryDto,
) -> SearchWorkstationOccupancyQuery {
    SearchWorkstationOccupancyQuery {
        start_date: dto.start_date,
        end_date: dto.end_date,
        open_hours_per_day: dto.open_hours_per_day,
    }
}

pub fn to_reporting_customer_dto(view: ReportingCustomerView) -> ReportingCustomerDto {
    ReportingCustomerDto {
        id: view.id,
        name: view.name,
        customer_type: view.customer_type,
        total_minutes: view.total_minutes,
        sales_total_cents: view.sales_total_cents,
        debt_total_cents: view.debt_total_cents,
        collected_total_cents: view.collected_total_cents,
        state: view.state,
    }
}

pub fn to_reporting_customer_detail_dto(
    view: ReportingCustomerDetailView,
) -> ReportingCustomerDetailDto {
    ReportingCustomerDetailDto {
        sales: view
            .sales
            .into_iter()
            .map(|sale| MonitoringSaleEventDto {
                label: sale.label,
                quantity: sale.quantity,
                price_cents: sale.price_cents,
                created_at: sale.created_at,
                debt_linked: sale.debt_linked,
            })
            .collect(),
        sessions: view
            .sessions
            .into_iter()
            .map(|session| MonitoringSessionEventDto {
                started_at: session.started_at,
                stopped_at: session.stopped_at,
                label: session.label,
                comment: String::new(),
                sales: vec![],
            })
            .collect(),
        total_collected_cents: view.total_collected_cents,
        total_debt_created_cents: view.total_debt_created_cents,
    }
}

fn to_workstation_occupancy_item_dto(view: WorkstationOccupancyItemView) -> WorkstationOccupancyItemDto {
    WorkstationOccupancyItemDto {
        workstation_id: view.workstation_id,
        workstation_name: view.workstation_name,
        occupied_seconds: view.occupied_seconds,
        occupied_hours: view.occupied_hours,
        occupancy_rate_percent: view.occupancy_rate_percent,
    }
}

pub fn to_workstation_occupancy_dto(view: WorkstationOccupancyView) -> WorkstationOccupancyDto {
    WorkstationOccupancyDto {
        start_date: view.start_date,
        end_date: view.end_date,
        days_count: view.days_count,
        open_hours_per_day: view.open_hours_per_day,
        total_occupied_seconds: view.total_occupied_seconds,
        total_occupied_hours: view.total_occupied_hours,
        total_occupancy_rate_percent: view.total_occupancy_rate_percent,
        items: view
            .items
            .into_iter()
            .map(to_workstation_occupancy_item_dto)
            .collect(),
    }
}

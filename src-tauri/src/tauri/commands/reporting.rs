use tauri::State;
use chrono::Local;

use crate::domain::model::customers::CustomerId;
use crate::application::error::ApplicationError;
use crate::application::usecases::reporting::SearchWorkstationOccupancyUseCase;
use crate::domain::port::customers::CustomerRepository;
use crate::domain::port::sales::SalesRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::tauri::dto::monitoring::{MonitoringSaleEventDto, MonitoringSessionEventDto};
use crate::tauri::dto::reporting::{
    ReportingCustomerDetailDto, ReportingCustomerDto, SearchReportingCustomersQueryDto,
    SearchWorkstationOccupancyQueryDto, WorkstationOccupancyDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::reporting::{
    to_search_workstation_occupancy_query, to_workstation_occupancy_dto,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_reporting_customers(
    state: State<'_, AppState>,
    query: SearchReportingCustomersQueryDto,
) -> Result<Vec<ReportingCustomerDto>, TransportErrorDto> {
    let customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let sales = state.sales_repository().map_err(to_transport_error_dto)?;
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;

    let term = query.term.unwrap_or_default().to_lowercase();
    let day_sessions = sessions
        .day_sessions(None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?;
    let business_date = current_iso_date();
    let day_sales = sales
        .sales_of_day(Some(&business_date), None, None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?;
    let open_debts = sales
        .open_debts(None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?;

    Ok((&*customers)
        .search(None, None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?
        .into_iter()
        .map(|customer| {
            let total_minutes = day_sessions
                .iter()
                .filter(|session| session.customer_name.eq_ignore_ascii_case(customer.full_name()))
                .map(|session| session.consumed_minutes)
                .sum::<u32>();
            let matching_sales = day_sales
                .iter()
                .filter(|sale| sale.customer_name.eq_ignore_ascii_case(customer.full_name()))
                .collect::<Vec<_>>();
            let sales_total_cents = matching_sales.iter().map(|sale| sale.amount_cents).sum::<u64>();
            let debt_total_cents = customer.total_open_debt_cents()
                + open_debts
                    .iter()
                    .filter(|debt| debt.customer_name.eq_ignore_ascii_case(customer.full_name()))
                    .map(|debt| debt.amount_cents)
                    .sum::<u64>();
            let collected_total_cents = matching_sales
                .iter()
                .filter(|sale| !sale.debt_created)
                .map(|sale| sale.amount_cents)
                .sum::<u64>();

            ReportingCustomerDto {
                id: customer.id().0,
                name: customer.full_name().to_string(),
                customer_type: customer.customer_type().as_str().to_string(),
                total_minutes,
                sales_total_cents,
                debt_total_cents,
                collected_total_cents,
                state: if debt_total_cents > 0 {
                    "Dette".to_string()
                } else {
                    "Paye".to_string()
                },
            }
        })
        .filter(|customer| term.is_empty() || customer.name.to_lowercase().contains(&term))
        .collect())
}

#[::tauri::command]
pub fn get_reporting_customer_detail(
    state: State<'_, AppState>,
    customer_id: u64,
    _start_date: Option<String>,
    _end_date: Option<String>,
) -> Result<ReportingCustomerDetailDto, TransportErrorDto> {
    let customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let sales = state.sales_repository().map_err(to_transport_error_dto)?;
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;

    let customer = (&*customers)
        .find_by_id(CustomerId(customer_id))
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?
        .ok_or_else(|| {
        to_transport_error_dto(crate::application::error::ApplicationError::not_found(
            "Detail historique introuvable.",
        ))
    })?;

    let business_date = current_iso_date();
    let matching_sales = (&*sales)
        .sales_of_day(Some(&business_date), None, None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?
        .into_iter()
        .filter(|sale| sale.customer_name.eq_ignore_ascii_case(customer.full_name()))
        .map(|sale| MonitoringSaleEventDto {
            label: sale.label,
            quantity: 1,
            price_cents: sale.amount_cents,
            created_at: sale.created_at,
            debt_linked: sale.debt_created,
        })
        .collect::<Vec<_>>();

    let matching_sessions = (&*sessions)
        .day_sessions(None)
        .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?
        .into_iter()
        .filter(|session| session.customer_name.eq_ignore_ascii_case(customer.full_name()))
        .map(|session| MonitoringSessionEventDto {
            started_at: session.started_at,
            stopped_at: session.ended_at.unwrap_or_default(),
            label: session.state,
            comment: String::new(),
            sales: vec![],
        })
        .collect::<Vec<_>>();

    let total_collected_cents = matching_sales
        .iter()
        .filter(|sale| !sale.debt_linked)
        .map(|sale| sale.price_cents)
        .sum::<u64>();
    let total_debt_created_cents = customer.total_open_debt_cents()
        + (&*sales)
            .open_debts(None)
            .map_err(|error| to_transport_error_dto(ApplicationError::from(error)))?
            .into_iter()
            .filter(|debt| debt.customer_name.eq_ignore_ascii_case(customer.full_name()))
            .map(|debt| debt.amount_cents)
            .sum::<u64>();

    Ok(ReportingCustomerDetailDto {
        sales: matching_sales,
        sessions: matching_sessions,
        total_collected_cents,
        total_debt_created_cents,
    })
}

#[::tauri::command]
pub fn search_workstation_occupancy(
    state: State<'_, AppState>,
    query: SearchWorkstationOccupancyQueryDto,
) -> Result<WorkstationOccupancyDto, TransportErrorDto> {
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    let workstations = state.workstations_repository().map_err(to_transport_error_dto)?;
    SearchWorkstationOccupancyUseCase::execute(
        &*sessions,
        &*workstations,
        to_search_workstation_occupancy_query(query),
    )
    .map(to_workstation_occupancy_dto)
    .map_err(to_transport_error_dto)
}

fn current_iso_date() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

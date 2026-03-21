use tauri::State;

use crate::application::usecases::customers::{
    CreateCustomerUseCase, GetCustomerDetailsUseCase, SearchCustomersUseCase, UpdateCustomerUseCase,
};
use crate::tauri::dto::customers::{
    CreateCustomerCommandDto, CustomerDetailsDto, CustomerSummaryDto, SearchCustomersQueryDto,
    UpdateCustomerCommandDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::customers::{
    to_create_customer_command, to_customer_details_dto, to_customer_summary_dto,
    to_search_customers_query, to_update_customer_command,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_customers(
    state: State<'_, AppState>,
    query: SearchCustomersQueryDto,
) -> Result<Vec<CustomerSummaryDto>, TransportErrorDto> {
    let mut repository = state.customers_repository().map_err(to_transport_error_dto)?;
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    SearchCustomersUseCase::execute(&mut *repository, &*sessions, to_search_customers_query(query))
        .map(|customers| customers.into_iter().map(to_customer_summary_dto).collect())
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_customer_details(
    state: State<'_, AppState>,
    id: u64,
) -> Result<CustomerDetailsDto, TransportErrorDto> {
    let repository = state.customers_repository().map_err(to_transport_error_dto)?;
    GetCustomerDetailsUseCase::execute(&*repository, id)
        .map(to_customer_details_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn create_customer(
    state: State<'_, AppState>,
    command: CreateCustomerCommandDto,
) -> Result<CustomerDetailsDto, TransportErrorDto> {
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    CreateCustomerUseCase::execute(
        &mut *customers,
        &*subscriptions,
        to_create_customer_command(command),
    )
    .map(to_customer_details_dto)
    .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_customer(
    state: State<'_, AppState>,
    command: UpdateCustomerCommandDto,
) -> Result<CustomerDetailsDto, TransportErrorDto> {
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    UpdateCustomerUseCase::execute(
        &mut *customers,
        &*subscriptions,
        to_update_customer_command(command),
    )
    .map(to_customer_details_dto)
    .map_err(to_transport_error_dto)
}

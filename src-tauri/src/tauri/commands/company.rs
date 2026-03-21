use tauri::State;

use crate::application::usecases::company::{GetCompanyProfileUseCase, UpsertCompanyProfileUseCase};
use crate::tauri::dto::company::CompanyProfileDto;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::company::{to_company_profile_dto, to_upsert_company_profile_command};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn get_company_profile(
    state: State<'_, AppState>,
) -> Result<CompanyProfileDto, TransportErrorDto> {
    let repository = state.company_repository().map_err(to_transport_error_dto)?;
    GetCompanyProfileUseCase::execute(&*repository)
        .map(to_company_profile_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn upsert_company_profile(
    state: State<'_, AppState>,
    command: CompanyProfileDto,
) -> Result<CompanyProfileDto, TransportErrorDto> {
    let mut repository = state.company_repository().map_err(to_transport_error_dto)?;
    UpsertCompanyProfileUseCase::execute(&mut *repository, to_upsert_company_profile_command(command))
        .map(to_company_profile_dto)
        .map_err(to_transport_error_dto)
}

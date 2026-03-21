use tauri::State;

use crate::application::usecases::workstations::{
    CreateWorkstationUseCase, GetWorkstationDetailsUseCase, SearchWorkstationsUseCase,
    UpdateWorkstationUseCase,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::workstations::{
    CreateWorkstationCommandDto, SearchWorkstationsQueryDto, UpdateWorkstationCommandDto,
    WorkstationDto,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::workstations::{
    to_create_workstation_command, to_search_workstations_query, to_update_workstation_command,
    to_workstation_dto,
};
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_workstations(
    state: State<'_, AppState>,
    query: SearchWorkstationsQueryDto,
) -> Result<Vec<WorkstationDto>, TransportErrorDto> {
    let repository = state.workstations_repository().map_err(to_transport_error_dto)?;
    SearchWorkstationsUseCase::execute(&*repository, to_search_workstations_query(query))
        .map(|items| items.into_iter().map(to_workstation_dto).collect())
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_workstation_details(
    state: State<'_, AppState>,
    id: u64,
) -> Result<WorkstationDto, TransportErrorDto> {
    let repository = state.workstations_repository().map_err(to_transport_error_dto)?;
    GetWorkstationDetailsUseCase::execute(&*repository, id)
        .map(to_workstation_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn create_workstation(
    state: State<'_, AppState>,
    command: CreateWorkstationCommandDto,
) -> Result<WorkstationDto, TransportErrorDto> {
    let mut repository = state.workstations_repository().map_err(to_transport_error_dto)?;
    CreateWorkstationUseCase::execute(&mut *repository, to_create_workstation_command(command))
        .map(to_workstation_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_workstation(
    state: State<'_, AppState>,
    command: UpdateWorkstationCommandDto,
) -> Result<WorkstationDto, TransportErrorDto> {
    let mut repository = state.workstations_repository().map_err(to_transport_error_dto)?;
    UpdateWorkstationUseCase::execute(&mut *repository, to_update_workstation_command(command))
        .map(to_workstation_dto)
        .map_err(to_transport_error_dto)
}

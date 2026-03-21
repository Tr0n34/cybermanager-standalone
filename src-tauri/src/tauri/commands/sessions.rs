use tauri::State;

use crate::application::usecases::sessions::{
    DeleteSessionUseCase, PauseSessionUseCase, PaySessionUseCase, ResumeSessionUseCase,
    SearchCurrentSessionsUseCase, SearchDaySessionsUseCase, StartSessionUseCase, StopSessionUseCase,
    UpdateSessionCommentUseCase, UpdateSessionWorkstationUseCase,
};
use crate::tauri::dto::sessions::{
    SearchSessionsQueryDto, SessionDto, StartSessionCommandDto, UpdateSessionCommentCommandDto,
    UpdateSessionWorkstationCommandDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::sessions::{
    to_search_sessions_query, to_session_dto, to_start_session_command, to_update_session_comment_command,
    to_update_session_workstation_command,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_current_sessions(
    state: State<'_, AppState>,
    query: SearchSessionsQueryDto,
) -> Result<Vec<SessionDto>, TransportErrorDto> {
    let repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let sales_repository = state.sales_repository().map_err(to_transport_error_dto)?;
    Ok(
        SearchCurrentSessionsUseCase::execute(&*repository, &*sales_repository, to_search_sessions_query(query))
            .map_err(to_transport_error_dto)?
            .into_iter()
            .map(to_session_dto)
            .collect(),
    )
}

#[::tauri::command]
pub fn search_day_sessions(
    state: State<'_, AppState>,
    query: SearchSessionsQueryDto,
) -> Result<Vec<SessionDto>, TransportErrorDto> {
    let repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    Ok(
        SearchDaySessionsUseCase::execute(&*repository, to_search_sessions_query(query))
            .map_err(to_transport_error_dto)?
            .into_iter()
            .map(to_session_dto)
            .collect(),
    )
}

#[::tauri::command]
pub fn start_session(
    state: State<'_, AppState>,
    command: StartSessionCommandDto,
) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let customers = state.customers_repository().map_err(to_transport_error_dto)?;
    StartSessionUseCase::execute(&mut *repository, &*customers, to_start_session_command(command))
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn pause_session(state: State<'_, AppState>, id: u64) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let sales_repository = state.sales_repository().map_err(to_transport_error_dto)?;
    PauseSessionUseCase::execute(&mut *repository, &*sales_repository, id)
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn resume_session(state: State<'_, AppState>, id: u64) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let sales_repository = state.sales_repository().map_err(to_transport_error_dto)?;
    ResumeSessionUseCase::execute(&mut *repository, &*sales_repository, id)
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn stop_session(state: State<'_, AppState>, id: u64) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let sales_repository = state.sales_repository().map_err(to_transport_error_dto)?;
    StopSessionUseCase::execute(&mut *repository, &*sales_repository, id)
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn pay_session(state: State<'_, AppState>, id: u64) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let sales_repository = state.sales_repository().map_err(to_transport_error_dto)?;
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    PaySessionUseCase::execute(&mut *repository, &*sales_repository, &mut *customers, id)
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn delete_session(state: State<'_, AppState>, id: u64) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    DeleteSessionUseCase::execute(&mut *repository, id)
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_session_comment(
    state: State<'_, AppState>,
    command: UpdateSessionCommentCommandDto,
) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    UpdateSessionCommentUseCase::execute(&mut *repository, to_update_session_comment_command(command))
        .map(to_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_session_workstation(
    state: State<'_, AppState>,
    command: UpdateSessionWorkstationCommandDto,
) -> Result<SessionDto, TransportErrorDto> {
    let mut repository = state.sessions_repository().map_err(to_transport_error_dto)?;
    let workstations = state.workstations_repository().map_err(to_transport_error_dto)?;
    UpdateSessionWorkstationUseCase::execute(
        &mut *repository,
        &*workstations,
        to_update_session_workstation_command(command),
    )
    .map(to_session_dto)
    .map_err(to_transport_error_dto)
}

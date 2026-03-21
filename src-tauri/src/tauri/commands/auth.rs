use tauri::State;

use crate::application::usecases::auth::{GetAuthStateUseCase, LoginUseCase, LogoutUseCase};
use crate::tauri::dto::auth::{AuthSessionDto, LoginCommandDto};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::auth::{to_auth_session_dto, to_login_command};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn get_auth_state(state: State<'_, AppState>) -> Result<AuthSessionDto, TransportErrorDto> {
    let repository = state.auth_repository().map_err(to_transport_error_dto)?;
    GetAuthStateUseCase::execute(&*repository)
        .map(to_auth_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn login(
    state: State<'_, AppState>,
    command: LoginCommandDto,
) -> Result<AuthSessionDto, TransportErrorDto> {
    let mut repository = state.auth_repository().map_err(to_transport_error_dto)?;
    LoginUseCase::execute(&mut *repository, to_login_command(command))
        .map(to_auth_session_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn logout(state: State<'_, AppState>) -> Result<AuthSessionDto, TransportErrorDto> {
    let mut repository = state.auth_repository().map_err(to_transport_error_dto)?;
    LogoutUseCase::execute(&mut *repository)
        .map(to_auth_session_dto)
        .map_err(to_transport_error_dto)
}

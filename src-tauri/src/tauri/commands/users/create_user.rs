use tauri::State;

use crate::application::usecases::users::CreateUserUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::users::{CreateUserCommandDto, UserDto};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::users::{to_create_user_command, to_user_dto};
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn create_user(
    state: State<'_, AppState>,
    command: CreateUserCommandDto,
) -> Result<UserDto, TransportErrorDto> {
    let mut repository = state.users_repository().map_err(to_transport_error_dto)?;
    CreateUserUseCase::execute(&mut *repository, to_create_user_command(command))
        .map(to_user_dto)
        .map_err(to_transport_error_dto)
}

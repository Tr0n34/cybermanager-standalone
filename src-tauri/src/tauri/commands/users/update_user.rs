use tauri::State;

use crate::application::usecases::users::UpdateUserUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::users::{UpdateUserCommandDto, UserDto};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::users::{to_update_user_command, to_user_dto};
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn update_user(
    state: State<'_, AppState>,
    command: UpdateUserCommandDto,
) -> Result<UserDto, TransportErrorDto> {
    let mut repository = state.users_repository().map_err(to_transport_error_dto)?;
    UpdateUserUseCase::execute(&mut *repository, to_update_user_command(command))
        .map(to_user_dto)
        .map_err(to_transport_error_dto)
}

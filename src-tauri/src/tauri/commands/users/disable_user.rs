use tauri::State;

use crate::application::usecases::users::DisableUserUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::users::UserDto;
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::users::to_user_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn disable_user(state: State<'_, AppState>, id: u64) -> Result<UserDto, TransportErrorDto> {
    let mut repository = state.users_repository().map_err(to_transport_error_dto)?;
    DisableUserUseCase::execute(&mut *repository, id)
        .map(to_user_dto)
        .map_err(to_transport_error_dto)
}

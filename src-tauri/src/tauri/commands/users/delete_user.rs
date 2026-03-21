use tauri::State;

use crate::application::usecases::users::DeleteUserUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn delete_user(state: State<'_, AppState>, id: u64) -> Result<(), TransportErrorDto> {
    let mut repository = state.users_repository().map_err(to_transport_error_dto)?;
    DeleteUserUseCase::execute(&mut *repository, id).map_err(to_transport_error_dto)
}

use tauri::State;

use crate::application::queries::users::GetUserDetailsQuery;
use crate::application::usecases::users::GetUserDetailsUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::users::UserDto;
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::users::to_user_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn get_user_details(state: State<'_, AppState>, id: u64) -> Result<UserDto, TransportErrorDto> {
    let repository = state.users_repository().map_err(to_transport_error_dto)?;
    GetUserDetailsUseCase::execute(&*repository, GetUserDetailsQuery { id })
        .map(to_user_dto)
        .map_err(to_transport_error_dto)
}

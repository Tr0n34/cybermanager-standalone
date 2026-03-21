use tauri::State;

use crate::application::usecases::users::SearchUsersUseCase;
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::users::{SearchUsersQueryDto, UserDto};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::users::{to_search_users_query, to_user_summary_dto};
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_users(
    state: State<'_, AppState>,
    query: SearchUsersQueryDto,
) -> Result<Vec<UserDto>, TransportErrorDto> {
    let repository = state.users_repository().map_err(to_transport_error_dto)?;
    SearchUsersUseCase::execute(&*repository, to_search_users_query(query))
        .map(|users| users.into_iter().map(to_user_summary_dto).collect())
        .map_err(to_transport_error_dto)
}

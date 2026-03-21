use crate::application::views::users::{UserDetailsView, UserSummaryView};
use crate::tauri::dto::users::UserDto;

pub fn to_user_dto(view: UserDetailsView) -> UserDto {
    UserDto {
        id: view.id,
        full_name: view.full_name,
        email: view.email,
        roles: view.roles,
        status: view.status,
    }
}

pub fn to_user_summary_dto(view: UserSummaryView) -> UserDto {
    UserDto {
        id: view.id,
        full_name: view.full_name,
        email: view.email,
        roles: view.roles,
        status: view.status,
    }
}

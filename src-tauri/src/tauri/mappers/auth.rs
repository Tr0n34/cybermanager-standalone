use crate::application::commands::auth::LoginCommand;
use crate::application::views::auth::AuthSessionView;
use crate::tauri::dto::auth::{AuthSessionDto, LoginCommandDto};

pub fn to_login_command(dto: LoginCommandDto) -> LoginCommand {
    LoginCommand {
        username: dto.username,
        password: dto.password,
    }
}

pub fn to_auth_session_dto(view: AuthSessionView) -> AuthSessionDto {
    AuthSessionDto {
        username: view.username,
        display_name: view.display_name,
        roles: view.roles,
        authenticated: view.authenticated,
    }
}

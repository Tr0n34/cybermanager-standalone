use crate::application::commands::users::{CreateUserCommand, UpdateUserCommand};
use crate::application::queries::users::SearchUsersQuery;
use crate::tauri::dto::users::{CreateUserCommandDto, SearchUsersQueryDto, UpdateUserCommandDto};

pub fn to_create_user_command(dto: CreateUserCommandDto) -> CreateUserCommand {
    CreateUserCommand {
        full_name: dto.full_name,
        email: dto.email,
        roles: dto.roles,
    }
}

pub fn to_update_user_command(dto: UpdateUserCommandDto) -> UpdateUserCommand {
    UpdateUserCommand {
        id: dto.id,
        full_name: dto.full_name,
        email: dto.email,
        roles: dto.roles,
    }
}

pub fn to_search_users_query(dto: SearchUsersQueryDto) -> SearchUsersQuery {
    SearchUsersQuery {
        term: dto.term,
        status: dto.status,
    }
}

use crate::application::commands::auth::LoginCommand;
use crate::application::error::ApplicationError;
use crate::application::views::auth::AuthSessionView;
use crate::domain::port::auth::AuthRepository;

pub struct GetAuthStateUseCase;
pub struct LoginUseCase;
pub struct LogoutUseCase;

impl GetAuthStateUseCase {
    pub fn execute(repository: &impl AuthRepository) -> Result<AuthSessionView, ApplicationError> {
        repository
            .current()
            .map(AuthSessionView::from)
            .map_err(ApplicationError::from)
    }
}

impl LoginUseCase {
    pub fn execute(
        repository: &mut impl AuthRepository,
        command: LoginCommand,
    ) -> Result<AuthSessionView, ApplicationError> {
        repository
            .login(&command.username, &command.password)
            .map(AuthSessionView::from)
            .map_err(ApplicationError::from)
    }
}

impl LogoutUseCase {
    pub fn execute(repository: &mut impl AuthRepository) -> Result<AuthSessionView, ApplicationError> {
        repository
            .logout()
            .map(AuthSessionView::from)
            .map_err(ApplicationError::from)
    }
}

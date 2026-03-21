use crate::application::error::ApplicationError;
use crate::application::views::users::UserDetailsView;
use crate::domain::model::users::UserId;
use crate::domain::port::users::UserRepository;

pub struct EnableUserUseCase;

impl EnableUserUseCase {
    pub fn execute(
        repository: &mut impl UserRepository,
        id: u64,
    ) -> Result<UserDetailsView, ApplicationError> {
        let mut user = repository
            .find_by_id(UserId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Utilisateur introuvable."))?;

        user.enable();
        repository.save(user.clone()).map_err(ApplicationError::from)?;

        Ok(UserDetailsView::from(user))
    }
}

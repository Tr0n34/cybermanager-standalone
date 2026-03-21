use crate::application::commands::users::UpdateUserCommand;
use crate::application::error::ApplicationError;
use crate::application::views::users::UserDetailsView;
use crate::domain::model::users::{AppRole, EmailAddress, UserId};
use crate::domain::port::users::UserRepository;

pub struct UpdateUserUseCase;

impl UpdateUserUseCase {
    pub fn execute(
        repository: &mut impl UserRepository,
        command: UpdateUserCommand,
    ) -> Result<UserDetailsView, ApplicationError> {
        let id = UserId(command.id);
        let mut user = repository
            .find_by_id(id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Utilisateur introuvable."))?;

        if let Some(existing) = repository
            .find_by_email(&command.email)
            .map_err(ApplicationError::from)?
        {
            if existing.id() != id {
                return Err(ApplicationError::conflict(
                    "Un utilisateur avec cet email existe deja.",
                ));
            }
        }

        let email = EmailAddress::parse(command.email).map_err(ApplicationError::validation)?;
        let roles = command
            .roles
            .iter()
            .map(|role| AppRole::parse(role).map_err(ApplicationError::validation))
            .collect::<Result<Vec<_>, _>>()?;

        user.update(command.full_name, email, roles)
            .map_err(ApplicationError::validation)?;

        repository.save(user.clone()).map_err(ApplicationError::from)?;

        Ok(UserDetailsView::from(user))
    }
}

use crate::application::commands::users::CreateUserCommand;
use crate::application::error::ApplicationError;
use crate::application::views::users::UserDetailsView;
use crate::domain::model::users::{AppRole, EmailAddress, User};
use crate::domain::port::users::UserRepository;

pub struct CreateUserUseCase;

impl CreateUserUseCase {
    pub fn execute(
        repository: &mut impl UserRepository,
        command: CreateUserCommand,
    ) -> Result<UserDetailsView, ApplicationError> {
        if repository
            .find_by_email(&command.email)
            .map_err(ApplicationError::from)?
            .is_some()
        {
            return Err(ApplicationError::conflict(
                "Un utilisateur avec cet email existe deja.",
            ));
        }

        let email = EmailAddress::parse(command.email).map_err(ApplicationError::validation)?;
        let roles = command
            .roles
            .iter()
            .map(|role| AppRole::parse(role).map_err(ApplicationError::validation))
            .collect::<Result<Vec<_>, _>>()?;

        let id = repository.next_id().map_err(ApplicationError::from)?;
        let user = User::create(id, command.full_name, email, roles)
            .map_err(ApplicationError::validation)?;

        repository.save(user.clone()).map_err(ApplicationError::from)?;

        Ok(UserDetailsView::from(user))
    }
}

#[cfg(test)]
mod tests {
    use super::CreateUserUseCase;
    use crate::application::commands::users::CreateUserCommand;
    use crate::infrastructure::repositories::users::InMemoryUserRepository;

    #[test]
    fn rejects_duplicate_email() {
        let mut repository = InMemoryUserRepository::default();

        let result = CreateUserUseCase::execute(
            &mut repository,
            CreateUserCommand {
                full_name: "Duplicate".to_string(),
                email: "admin@cybermanager.local".to_string(),
                roles: vec!["ADMINISTRATOR".to_string()],
            },
        );

        assert!(result.is_err());
        assert_eq!(result.err().map(|error| error.code), Some("CONFLICT"));
    }
}

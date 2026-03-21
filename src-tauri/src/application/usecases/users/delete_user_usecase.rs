use crate::application::error::ApplicationError;
use crate::domain::model::users::UserId;
use crate::domain::port::users::UserRepository;

pub struct DeleteUserUseCase;

impl DeleteUserUseCase {
    pub fn execute(repository: &mut impl UserRepository, id: u64) -> Result<(), ApplicationError> {
        if repository.delete(UserId(id)).map_err(ApplicationError::from)? {
            Ok(())
        } else {
            Err(ApplicationError::not_found("Utilisateur introuvable."))
        }
    }
}

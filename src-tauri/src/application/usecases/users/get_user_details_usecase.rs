use crate::application::error::ApplicationError;
use crate::application::queries::users::GetUserDetailsQuery;
use crate::application::views::users::UserDetailsView;
use crate::domain::port::users::UserRepository;

pub struct GetUserDetailsUseCase;

impl GetUserDetailsUseCase {
    pub fn execute(
        repository: &impl UserRepository,
        query: GetUserDetailsQuery,
    ) -> Result<UserDetailsView, ApplicationError> {
        repository
            .find_by_id(crate::domain::model::users::UserId(query.id))
            .map_err(ApplicationError::from)?
            .map(UserDetailsView::from)
            .ok_or_else(|| ApplicationError::not_found("Utilisateur introuvable."))
    }
}

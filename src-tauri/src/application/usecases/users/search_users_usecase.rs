use crate::application::error::ApplicationError;
use crate::application::queries::users::SearchUsersQuery;
use crate::application::views::users::UserSummaryView;
use crate::domain::model::users::UserStatus;
use crate::domain::port::users::UserRepository;

pub struct SearchUsersUseCase;

impl SearchUsersUseCase {
    pub fn execute(
        repository: &impl UserRepository,
        query: SearchUsersQuery,
    ) -> Result<Vec<UserSummaryView>, ApplicationError> {
        let status = query
            .status
            .as_deref()
            .map(UserStatus::parse)
            .transpose()
            .map_err(ApplicationError::validation)?;

        Ok(repository
            .search(query.term.as_deref(), status)
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(UserSummaryView::from)
            .collect())
    }
}

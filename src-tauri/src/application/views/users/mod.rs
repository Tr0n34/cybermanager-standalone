mod user_details_view;
mod user_summary_view;

use crate::domain::model::users::User;

pub use user_details_view::UserDetailsView;
pub use user_summary_view::UserSummaryView;

impl From<User> for UserSummaryView {
    fn from(value: User) -> Self {
        Self {
            id: value.id().0,
            full_name: value.full_name().to_string(),
            email: value.email().value().to_string(),
            roles: value
                .roles()
                .iter()
                .map(|role| role.as_str().to_string())
                .collect(),
            status: value.status().as_str().to_string(),
        }
    }
}

impl From<User> for UserDetailsView {
    fn from(value: User) -> Self {
        Self {
            id: value.id().0,
            full_name: value.full_name().to_string(),
            email: value.email().value().to_string(),
            roles: value
                .roles()
                .iter()
                .map(|role| role.as_str().to_string())
                .collect(),
            status: value.status().as_str().to_string(),
        }
    }
}

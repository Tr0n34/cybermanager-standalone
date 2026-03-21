use crate::domain::model::auth::AuthSession;

#[derive(Clone, Debug)]
pub struct AuthSessionView {
    pub username: String,
    pub display_name: String,
    pub roles: Vec<String>,
    pub authenticated: bool,
}

impl From<AuthSession> for AuthSessionView {
    fn from(value: AuthSession) -> Self {
        Self {
            username: value.username,
            display_name: value.display_name,
            roles: value.roles,
            authenticated: value.authenticated,
        }
    }
}

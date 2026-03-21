use crate::domain::error::DomainError;
use crate::domain::model::auth::AuthSession;

pub trait AuthRepository {
    fn current(&self) -> Result<AuthSession, DomainError>;
    fn login(&mut self, username: &str, password: &str) -> Result<AuthSession, DomainError>;
    fn logout(&mut self) -> Result<AuthSession, DomainError>;
}

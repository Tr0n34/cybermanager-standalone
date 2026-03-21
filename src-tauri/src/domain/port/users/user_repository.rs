use crate::domain::error::DomainError;
use crate::domain::model::users::{User, UserId, UserStatus};

pub trait UserRepository {
    fn next_id(&mut self) -> Result<UserId, DomainError>;
    fn save(&mut self, user: User) -> Result<(), DomainError>;
    fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError>;
    fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    fn search(&self, term: Option<&str>, status: Option<UserStatus>) -> Result<Vec<User>, DomainError>;
    fn delete(&mut self, id: UserId) -> Result<bool, DomainError>;
}

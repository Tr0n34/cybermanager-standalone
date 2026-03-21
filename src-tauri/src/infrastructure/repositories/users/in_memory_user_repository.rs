use crate::domain::error::DomainError;
use crate::domain::model::users::{AppRole, EmailAddress, User, UserId, UserStatus};
use crate::domain::port::users::UserRepository;

pub struct InMemoryUserRepository {
    next_id: u64,
    users: Vec<User>,
}

impl Default for InMemoryUserRepository {
    fn default() -> Self {
        Self {
            next_id: 1,
            users: vec![],
        }
    }
}

impl UserRepository for InMemoryUserRepository {
    fn next_id(&mut self) -> Result<UserId, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        Ok(UserId(id))
    }

    fn save(&mut self, user: User) -> Result<(), DomainError> {
        if let Some(existing) = self.users.iter_mut().find(|item| item.id() == user.id()) {
            *existing = user;
            return Ok(());
        }

        self.users.push(user);
        Ok(())
    }

    fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError> {
        Ok(self.users.iter().find(|user| user.id() == id).cloned())
    }

    fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let normalized = email.trim().to_lowercase();
        Ok(self.users
            .iter()
            .find(|user| user.email().value() == normalized)
            .cloned())
    }

    fn search(&self, term: Option<&str>, status: Option<UserStatus>) -> Result<Vec<User>, DomainError> {
        let mut users = self
            .users
            .iter()
            .filter(|user| term.is_none_or(|value| user.matches_term(value)))
            .filter(|user| status.is_none_or(|value| user.status() == value))
            .cloned()
            .collect::<Vec<_>>();

        users.sort_by(|left, right| left.full_name().cmp(right.full_name()));
        Ok(users)
    }

    fn delete(&mut self, id: UserId) -> Result<bool, DomainError> {
        let before = self.users.len();
        self.users.retain(|user| user.id() != id);
        Ok(before != self.users.len())
    }
}

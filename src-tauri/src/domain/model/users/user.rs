use crate::domain::model::users::{AppRole, EmailAddress, UserId, UserStatus};

#[derive(Clone, Debug)]
pub struct User {
    id: UserId,
    full_name: String,
    email: EmailAddress,
    roles: Vec<AppRole>,
    status: UserStatus,
}

impl User {
    pub fn create(
        id: UserId,
        full_name: impl Into<String>,
        email: EmailAddress,
        roles: Vec<AppRole>,
    ) -> Result<Self, String> {
        let full_name = full_name.into().trim().to_string();

        if full_name.is_empty() {
            return Err("Le nom complet est requis.".to_string());
        }

        if roles.is_empty() {
            return Err("Un utilisateur doit posseder au moins un role.".to_string());
        }

        Ok(Self {
            id,
            full_name,
            email,
            roles,
            status: UserStatus::Active,
        })
    }

    pub fn update(
        &mut self,
        full_name: impl Into<String>,
        email: EmailAddress,
        roles: Vec<AppRole>,
    ) -> Result<(), String> {
        let full_name = full_name.into().trim().to_string();

        if full_name.is_empty() {
            return Err("Le nom complet est requis.".to_string());
        }

        if roles.is_empty() {
            return Err("Un utilisateur doit posseder au moins un role.".to_string());
        }

        self.full_name = full_name;
        self.email = email;
        self.roles = roles;

        Ok(())
    }

    pub fn enable(&mut self) {
        self.status = UserStatus::Active;
    }

    pub fn disable(&mut self) {
        self.status = UserStatus::Disabled;
    }

    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn full_name(&self) -> &str {
        &self.full_name
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    pub fn roles(&self) -> &[AppRole] {
        &self.roles
    }

    pub fn status(&self) -> UserStatus {
        self.status
    }

    #[allow(dead_code)]
    pub fn matches_term(&self, term: &str) -> bool {
        let term = term.trim().to_lowercase();

        if term.is_empty() {
            return true;
        }

        self.full_name.to_lowercase().contains(&term) || self.email.value().contains(&term)
    }
}

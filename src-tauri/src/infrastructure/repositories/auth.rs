use crate::domain::error::DomainError;
use crate::domain::model::auth::AuthSession;
use crate::domain::port::auth::AuthRepository;

pub struct InMemoryAuthRepository {
    current: AuthSession,
}

impl Default for InMemoryAuthRepository {
    fn default() -> Self {
        Self {
            current: AuthSession {
                username: String::new(),
                display_name: String::new(),
                roles: vec![],
                authenticated: false,
            },
        }
    }
}

impl AuthRepository for InMemoryAuthRepository {
    fn current(&self) -> Result<AuthSession, DomainError> {
        Ok(self.current.clone())
    }

    fn login(&mut self, username: &str, password: &str) -> Result<AuthSession, DomainError> {
        let normalized = username.trim().to_lowercase();
        if normalized.is_empty() {
            return Err(DomainError::validation(
                "Le nom d'utilisateur est requis.",
            ));
        }

        if password.trim().is_empty() {
            return Err(DomainError::validation("Le mot de passe est requis."));
        }

        Err(DomainError::infrastructure(
            "SERVICE_UNAVAILABLE",
            format!(
                "Authentification indisponible sans backend persistant configure pour l'utilisateur {}.",
                normalized
            ),
        ))
    }

    fn logout(&mut self) -> Result<AuthSession, DomainError> {
        self.current = AuthSession {
            username: String::new(),
            display_name: String::new(),
            roles: vec![],
            authenticated: false,
        };
        Ok(self.current.clone())
    }
}

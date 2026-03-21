use std::sync::Mutex;

use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::auth::AuthSession;
use crate::domain::port::auth::AuthRepository;
use crate::infrastructure::postgres::error::{lock_client, map_connection_error, map_query_error};

pub struct PostgresAuthRepository {
    client: Mutex<Client>,
}

impl PostgresAuthRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| map_connection_error("Connexion PostgreSQL auth impossible", error))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl AuthRepository for PostgresAuthRepository {
    fn current(&self) -> Result<AuthSession, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL auth impossible")?;
        let row = client
            .query_opt(
                "
                SELECT username, display_name, roles, authenticated
                FROM cybermanager.cm_auth_state
                WHERE id = 1
                ",
                &[],
            )
            .map_err(|error| map_query_error("Lecture de l'etat auth impossible", error))?;

        Ok(row.map(|entry| AuthSession {
            username: entry.get::<_, String>("username"),
            display_name: entry.get::<_, String>("display_name"),
            roles: parse_roles(entry.get::<_, String>("roles").as_str()),
            authenticated: entry.get::<_, bool>("authenticated"),
        })
        .unwrap_or(AuthSession {
            username: String::new(),
            display_name: String::new(),
            roles: Vec::new(),
            authenticated: false,
        }))
    }

    fn login(&mut self, username: &str, _password: &str) -> Result<AuthSession, DomainError> {
        let normalized = username.trim().to_lowercase();
        if normalized.is_empty() {
            return Err(DomainError::validation("Le nom d'utilisateur est requis."));
        }

        let session = AuthSession {
            username: normalized,
            display_name: "Equipe Comptoir".to_string(),
            roles: vec!["EMPLOYEE".to_string()],
            authenticated: true,
        };

        let mut client = lock_client(&self.client, "Acces PostgreSQL auth impossible")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_auth_state (id, username, display_name, roles, authenticated)
                VALUES (1, $1, $2, $3, $4)
                ON CONFLICT (id) DO UPDATE
                SET username = EXCLUDED.username,
                    display_name = EXCLUDED.display_name,
                    roles = EXCLUDED.roles,
                    authenticated = EXCLUDED.authenticated
                ",
                &[
                    &session.username,
                    &session.display_name,
                    &session.roles.join(","),
                    &session.authenticated,
                ],
            )
            .map_err(|error| map_query_error("Sauvegarde auth impossible", error))?;

        Ok(session)
    }

    fn logout(&mut self) -> Result<AuthSession, DomainError> {
        let current = self.current()?;
        let session = AuthSession {
            authenticated: false,
            ..current
        };

        let mut client = lock_client(&self.client, "Acces PostgreSQL auth impossible")?;
        client
            .execute(
            "
            INSERT INTO cybermanager.cm_auth_state (id, username, display_name, roles, authenticated)
            VALUES (1, $1, $2, $3, $4)
            ON CONFLICT (id) DO UPDATE
            SET username = EXCLUDED.username,
                display_name = EXCLUDED.display_name,
                roles = EXCLUDED.roles,
                authenticated = EXCLUDED.authenticated
            ",
            &[
                &session.username,
                &session.display_name,
                &session.roles.join(","),
                &session.authenticated,
            ],
        )
        .map_err(|error| map_query_error("Deconnexion auth impossible", error))?;

        Ok(session)
    }
}

fn parse_roles(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_string)
        .collect()
}

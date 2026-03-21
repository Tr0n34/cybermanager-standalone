use std::sync::Mutex;

use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::users::{AppRole, EmailAddress, User, UserId, UserStatus};
use crate::domain::port::users::UserRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error, map_transaction_error};

pub struct PostgresUserRepository {
    client: Mutex<Client>,
}

impl PostgresUserRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL utilisateurs impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl UserRepository for PostgresUserRepository {
    fn next_id(&mut self) -> Result<UserId, DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_users", &[])
            .map_err(|error| map_query_error("next user id", error))?;
        Ok(UserId(row.get::<_, i64>("next_id") as u64))
    }

    fn save(&mut self, user: User) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let (first_name, last_name) = split_full_name(user.full_name());
        let mut transaction = client
            .transaction()
            .map_err(|error| map_transaction_error("users transaction", error))?;
        transaction
            .execute(
                "
                INSERT INTO cybermanager.cm_users
                    (id, first_name, last_name, email, password_hash, status)
                VALUES ($1, $2, $3, $4, $5, $6)
                ON CONFLICT (id) DO UPDATE
                SET first_name = EXCLUDED.first_name,
                    last_name = EXCLUDED.last_name,
                    email = EXCLUDED.email,
                    status = EXCLUDED.status
                ",
                &[
                    &(user.id().0 as i64),
                    &first_name,
                    &last_name,
                    &user.email().value(),
                    &"local",
                    &user.status().as_str(),
                ],
            )
            .map_err(|error| map_query_error("upsert user", error))?;
        transaction
            .execute(
                "DELETE FROM cybermanager.cm_user_roles WHERE user_id = $1",
                &[&(user.id().0 as i64)],
            )
            .map_err(|error| map_query_error("delete user roles", error))?;
        for role in user.roles() {
            transaction
                .execute(
                    "INSERT INTO cybermanager.cm_user_roles (user_id, role) VALUES ($1, $2)",
                    &[&(user.id().0 as i64), &role.as_str()],
                )
                .map_err(|error| map_query_error("insert user role", error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_transaction_error("commit users", error))?;
        Ok(())
    }

    fn find_by_id(&self, id: UserId) -> Result<Option<User>, DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, first_name, last_name, email, status
                FROM cybermanager.cm_users
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find user by id", error))?;
        row.map(|row| map_user_row(&mut client, row)).transpose()
    }

    fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let normalized = email.trim().to_lowercase();
        let row = client
            .query_opt(
                "
                SELECT id, first_name, last_name, email, status
                FROM cybermanager.cm_users
                WHERE email = $1
                ",
                &[&normalized],
            )
            .map_err(|error| map_query_error("find user by email", error))?;
        row.map(|row| map_user_row(&mut client, row)).transpose()
    }

    fn search(&self, term: Option<&str>, status: Option<UserStatus>) -> Result<Vec<User>, DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let status = status.map(|value| value.as_str().to_string());
        let rows = client
            .query(
                "
                SELECT id, first_name, last_name, email, status
                FROM cybermanager.cm_users
                WHERE ($1::text IS NULL
                    OR LOWER(first_name || ' ' || last_name) LIKE '%' || $1 || '%'
                    OR LOWER(email) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR status = $2)
                ORDER BY first_name, last_name
                ",
                &[&term, &status],
            )
            .map_err(|error| map_query_error("search users", error))?;
        rows.into_iter()
            .map(|row| map_user_row(&mut client, row))
            .collect()
    }

    fn delete(&mut self, id: UserId) -> Result<bool, DomainError> {
        let mut client = lock_client(&self.client, "postgres users client lock")?;
        let deleted = client
            .execute("DELETE FROM cybermanager.cm_users WHERE id = $1", &[&(id.0 as i64)])
            .map_err(|error| map_query_error("delete user", error))?;
        Ok(deleted > 0)
    }
}

fn map_user_row(client: &mut Client, row: postgres::Row) -> Result<User, DomainError> {
    let id = row.get::<_, i64>("id") as u64;
    let full_name = format!("{} {}", row.get::<_, String>("first_name"), row.get::<_, String>("last_name"))
        .trim()
        .to_string();
    let email = EmailAddress::parse(row.get::<_, String>("email"))
        .map_err(|error| DomainError::validation(error.to_string()))?;
    let status = UserStatus::parse(&row.get::<_, String>("status"))
        .map_err(|error| DomainError::validation(error.to_string()))?;
    let roles = client
        .query(
            "SELECT role FROM cybermanager.cm_user_roles WHERE user_id = $1 ORDER BY role ASC",
            &[&(id as i64)],
        )
        .map_err(|error| map_query_error("user roles query", error))?
        .into_iter()
        .map(|entry| AppRole::parse(&entry.get::<_, String>("role")))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| DomainError::validation(error.to_string()))?;
    let mut user = User::create(UserId(id), full_name, email, roles)
        .map_err(|error| DomainError::validation(error.to_string()))?;
    if status == UserStatus::Disabled {
        user.disable();
    }
    Ok(user)
}

fn split_full_name(value: &str) -> (String, String) {
    let normalized = value.trim();
    let mut parts = normalized.splitn(2, ' ');
    let first_name = parts.next().unwrap_or("").trim().to_string();
    let last_name = parts.next().unwrap_or("").trim().to_string();
    (first_name, last_name)
}

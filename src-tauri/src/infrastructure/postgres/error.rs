use std::fmt::Display;
use std::sync::{Mutex, MutexGuard, PoisonError};

use postgres::{Client, Error as PostgresError};

use crate::domain::error::DomainError;

pub fn lock_client<'a>(
    client: &'a Mutex<Client>,
    context: &'static str,
) -> Result<MutexGuard<'a, Client>, DomainError> {
    client
        .lock()
        .map_err(|error| map_lock_error(context, error))
}

pub fn map_connection_error(context: &'static str, error: impl Display) -> String {
    format!("{context}: {error}")
}

pub fn map_query_error(context: &'static str, error: PostgresError) -> DomainError {
    DomainError::infrastructure(
        "DATABASE_QUERY_ERROR",
        format!("{context}: {error}"),
    )
}

pub fn map_transaction_error(context: &'static str, error: PostgresError) -> DomainError {
    DomainError::infrastructure(
        "DATABASE_TRANSACTION_ERROR",
        format!("{context}: {error}"),
    )
}

fn map_lock_error(context: &'static str, _error: PoisonError<MutexGuard<'_, Client>>) -> DomainError {
    DomainError::infrastructure(
        "DATABASE_LOCK_ERROR",
        format!("{context}: verrou PostgreSQL indisponible"),
    )
}

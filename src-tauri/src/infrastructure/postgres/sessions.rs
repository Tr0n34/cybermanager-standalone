use std::sync::Mutex;

use chrono::{NaiveDate, NaiveDateTime};
use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::sessions::SessionRecord;
use crate::domain::port::sessions::SessionRepository;
use crate::infrastructure::postgres::error::{lock_client, map_connection_error, map_query_error};

pub struct PostgresSessionRepository {
    client: Mutex<Client>,
}

impl PostgresSessionRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| map_connection_error("Connexion PostgreSQL sessions impossible", error))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl SessionRepository for PostgresSessionRepository {
    fn current_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        Ok(client
            .query(
                "
                SELECT s.id, s.customer_name, s.customer_type, s.state, s.credit_minutes, s.amount_due_cents,
                       s.consumed_seconds, s.consumed_minutes, s.started_at, s.ended_at, s.paused, s.comment,
                       s.workstation_id, w.name AS workstation_name, c.email AS customer_email, c.phone AS customer_phone
                FROM cybermanager.cm_sessions s
                LEFT JOIN cybermanager.cm_workstations w ON w.id = s.workstation_id
                LEFT JOIN cybermanager.cm_customers c ON LOWER(c.full_name) = LOWER(s.customer_name)
                WHERE s.state <> 'Paye'
                  AND ($1::text IS NULL OR LOWER(customer_name) LIKE '%' || $1 || '%')
                ORDER BY s.id ASC
                ",
                &[&term],
            )
            .map_err(|error| map_query_error("Recherche des sessions en cours impossible", error))?
            .into_iter()
            .map(map_session_row)
            .collect())
    }

    fn day_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        Ok(client
            .query(
                "
                SELECT s.id, s.customer_name, s.customer_type, s.state, s.credit_minutes, s.amount_due_cents,
                       s.consumed_seconds, s.consumed_minutes, s.started_at, s.ended_at, s.paused, s.comment,
                       s.workstation_id, w.name AS workstation_name, c.email AS customer_email, c.phone AS customer_phone
                FROM cybermanager.cm_sessions s
                LEFT JOIN cybermanager.cm_workstations w ON w.id = s.workstation_id
                LEFT JOIN cybermanager.cm_customers c ON LOWER(c.full_name) = LOWER(s.customer_name)
                WHERE ($1::text IS NULL OR LOWER(customer_name) LIKE '%' || $1 || '%')
                ORDER BY s.id ASC
                ",
                &[&term],
            )
            .map_err(|error| map_query_error("Recherche des sessions du jour impossible", error))?
            .into_iter()
            .map(map_session_row)
            .collect())
    }

    fn period_sessions(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Result<Vec<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        let start_date = parse_filter_date(start_date)?;
        let end_date = parse_filter_date(end_date)?;
        Ok(client
            .query(
                "
                SELECT s.id, s.customer_name, s.customer_type, s.state, s.credit_minutes, s.amount_due_cents,
                       s.consumed_seconds, s.consumed_minutes, s.started_at, s.ended_at, s.paused, s.comment,
                       s.workstation_id, w.name AS workstation_name, c.email AS customer_email, c.phone AS customer_phone
                FROM cybermanager.cm_sessions s
                LEFT JOIN cybermanager.cm_workstations w ON w.id = s.workstation_id
                LEFT JOIN cybermanager.cm_customers c ON LOWER(c.full_name) = LOWER(s.customer_name)
                WHERE s.workstation_id IS NOT NULL
                  AND ($1::date IS NULL OR COALESCE(s.ended_at, NOW()) >= $1::date)
                  AND ($2::date IS NULL OR s.started_at < ($2::date + INTERVAL '1 day'))
                ORDER BY s.started_at ASC, s.id ASC
                ",
                &[&start_date, &end_date],
            )
            .map_err(|error| map_query_error("Recherche des sessions par periode impossible", error))?
            .into_iter()
            .map(map_session_row)
            .collect())
    }

    fn find_by_id(&self, id: u64) -> Result<Option<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        Ok(client
            .query_opt(
                "
                SELECT s.id, s.customer_name, s.customer_type, s.state, s.credit_minutes, s.amount_due_cents,
                       s.consumed_seconds, s.consumed_minutes, s.started_at, s.ended_at, s.paused, s.comment,
                       s.workstation_id, w.name AS workstation_name, c.email AS customer_email, c.phone AS customer_phone
                FROM cybermanager.cm_sessions s
                LEFT JOIN cybermanager.cm_workstations w ON w.id = s.workstation_id
                LEFT JOIN cybermanager.cm_customers c ON LOWER(c.full_name) = LOWER(s.customer_name)
                WHERE s.id = $1
                ",
                &[&(id as i64)],
            )
            .map_err(|error| map_query_error("Lecture d'une session impossible", error))?
            .map(map_session_row))
    }

    fn delete(&mut self, id: u64) -> Result<Option<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        Ok(client
            .query_opt(
                "
                DELETE FROM cybermanager.cm_sessions
                WHERE id = $1
                RETURNING id, customer_name, customer_type, state, credit_minutes, amount_due_cents,
                          consumed_seconds, consumed_minutes, started_at, ended_at, paused, comment, workstation_id
                ",
                &[&(id as i64)],
            )
            .map_err(|error| map_query_error("Suppression d'une session impossible", error))?
            .map(map_session_row_without_join))
    }

    fn update_comment(&mut self, id: u64, comment: &str) -> Result<Option<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        Ok(client
            .query_opt(
                "
                UPDATE cybermanager.cm_sessions
                SET comment = $2
                WHERE id = $1
                RETURNING id, customer_name, customer_type, state, credit_minutes, amount_due_cents,
                          consumed_seconds, consumed_minutes, started_at, ended_at, paused, comment, workstation_id
                ",
                &[&(id as i64), &comment],
            )
            .map_err(|error| map_query_error("Mise a jour du commentaire de session impossible", error))?
            .map(map_session_row_without_join))
    }

    fn update_workstation(
        &mut self,
        id: u64,
        workstation_id: Option<u64>,
        workstation_name: Option<&str>,
    ) -> Result<Option<SessionRecord>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        Ok(client
            .query_opt(
                "
                UPDATE cybermanager.cm_sessions
                SET workstation_id = $2
                WHERE id = $1
                RETURNING id, customer_name, customer_type, state, credit_minutes, amount_due_cents,
                          consumed_seconds, consumed_minutes, started_at, ended_at, paused, comment, workstation_id
                ",
                &[&(id as i64), &workstation_id.map(|value| value as i64)],
            )
            .map_err(|error| map_query_error("Mise a jour du poste de session impossible", error))?
            .map(|row| {
                let mut session = map_session_row_without_join(row);
                session.workstation_name = workstation_name.map(str::to_string);
                session
            }))
    }

    fn save(&mut self, session: SessionRecord) -> Result<SessionRecord, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        let started_at = parse_datetime(&session.started_at);
        let ended_at = session.ended_at.as_deref().map(parse_datetime);
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_sessions
                    (id, customer_name, customer_type, state, credit_minutes, amount_due_cents,
                     consumed_seconds, consumed_minutes, started_at, ended_at, paused, comment, workstation_id)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
                ON CONFLICT (id) DO UPDATE
                SET customer_name = EXCLUDED.customer_name,
                    customer_type = EXCLUDED.customer_type,
                    state = EXCLUDED.state,
                    credit_minutes = EXCLUDED.credit_minutes,
                    amount_due_cents = EXCLUDED.amount_due_cents,
                    consumed_seconds = EXCLUDED.consumed_seconds,
                    consumed_minutes = EXCLUDED.consumed_minutes,
                    started_at = EXCLUDED.started_at,
                    ended_at = EXCLUDED.ended_at,
                    paused = EXCLUDED.paused,
                    comment = EXCLUDED.comment,
                    workstation_id = EXCLUDED.workstation_id
                ",
                &[
                    &(session.id as i64),
                    &session.customer_name,
                    &session.customer_type,
                    &session.state,
                    &session.credit_minutes,
                    &(session.amount_due_cents as i64),
                    &(session.consumed_seconds as i32),
                    &(session.consumed_minutes as i32),
                    &started_at,
                    &ended_at,
                    &session.paused,
                    &session.comment,
                    &session.workstation_id.map(|value| value as i64),
                ],
            )
            .map_err(|error| map_query_error("Sauvegarde d'une session impossible", error))?;
        Ok(session)
    }

    fn next_id(&mut self) -> Result<u64, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL sessions impossible")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_sessions", &[])
            .map_err(|error| map_query_error("Calcul du prochain identifiant de session impossible", error))?;
        Ok(row.get::<_, i64>("next_id") as u64)
    }
}

fn map_session_row(row: postgres::Row) -> SessionRecord {
    SessionRecord {
        id: row.get::<_, i64>("id") as u64,
        customer_name: row.get("customer_name"),
        customer_email: row.get::<_, Option<String>>("customer_email"),
        customer_phone: row.get::<_, Option<String>>("customer_phone"),
        customer_type: row.get("customer_type"),
        workstation_id: row.get::<_, Option<i64>>("workstation_id").map(|value| value as u64),
        workstation_name: row.get::<_, Option<String>>("workstation_name"),
        comment: row.get("comment"),
        state: row.get("state"),
        credit_minutes: row.get("credit_minutes"),
        amount_due_cents: row.get::<_, i64>("amount_due_cents") as u64,
        consumed_seconds: row.get::<_, i32>("consumed_seconds") as u32,
        consumed_minutes: row.get::<_, i32>("consumed_minutes") as u32,
        started_at: row.get::<_, NaiveDateTime>("started_at").format("%d/%m/%Y %H:%M:%S").to_string(),
        ended_at: row
            .get::<_, Option<NaiveDateTime>>("ended_at")
            .map(|value| value.format("%d/%m/%Y %H:%M:%S").to_string()),
        paused: row.get("paused"),
    }
}

fn map_session_row_without_join(row: postgres::Row) -> SessionRecord {
    SessionRecord {
        id: row.get::<_, i64>("id") as u64,
        customer_name: row.get("customer_name"),
        customer_email: None,
        customer_phone: None,
        customer_type: row.get("customer_type"),
        workstation_id: row.get::<_, Option<i64>>("workstation_id").map(|value| value as u64),
        workstation_name: None,
        comment: row.get("comment"),
        state: row.get("state"),
        credit_minutes: row.get("credit_minutes"),
        amount_due_cents: row.get::<_, i64>("amount_due_cents") as u64,
        consumed_seconds: row.get::<_, i32>("consumed_seconds") as u32,
        consumed_minutes: row.get::<_, i32>("consumed_minutes") as u32,
        started_at: row.get::<_, NaiveDateTime>("started_at").format("%d/%m/%Y %H:%M:%S").to_string(),
        ended_at: row
            .get::<_, Option<NaiveDateTime>>("ended_at")
            .map(|value| value.format("%d/%m/%Y %H:%M:%S").to_string()),
        paused: row.get("paused"),
    }
}

fn parse_datetime(value: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M"))
        .unwrap_or_else(|_| chrono::Local::now().naive_local())
}

fn parse_filter_date(value: Option<&str>) -> Result<Option<NaiveDate>, DomainError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(Some)
        .map_err(|error| DomainError::validation(format!("Date de filtre session invalide `{value}`: {error}")))
}

#[cfg(test)]
mod tests {
    use super::PostgresSessionRepository;
    use crate::infrastructure::configuration::AppConfig;
    use crate::domain::model::sessions::SessionRecord;
    use crate::domain::port::sessions::SessionRepository;
    use postgres::{Client, NoTls};

    #[test]
    fn persists_session_roundtrip_in_postgres() {
        let database_url = AppConfig::from_environment()
            .database_url
            .expect("database url");
        let mut repository = PostgresSessionRepository::new(&database_url).expect("postgres repo");
        let session = SessionRecord {
            id: repository.next_id().expect("next session id"),
            customer_name: "Client session pg".to_string(),
            customer_email: None,
            customer_phone: None,
            customer_type: "WALK_IN".to_string(),
            workstation_id: None,
            workstation_name: None,
            comment: String::new(),
            state: "En cours".to_string(),
            credit_minutes: 0,
            amount_due_cents: 0,
            consumed_seconds: 30,
            consumed_minutes: 0,
            started_at: chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string(),
            ended_at: None,
            paused: false,
        };
        let id = session.id;

        repository.save(session).expect("save session");
        let loaded = repository
            .find_by_id(id)
            .expect("query session")
            .expect("stored session");

        assert_eq!(loaded.customer_name, "Client session pg");
        assert_eq!(loaded.customer_type, "WALK_IN");

        let mut client = Client::connect(&database_url, NoTls).expect("cleanup client");
        client
            .execute(
                "DELETE FROM cybermanager.cm_sessions WHERE id = $1",
                &[&(id as i64)],
            )
            .expect("cleanup session");
    }
}

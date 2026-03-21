use std::sync::Mutex;

use postgres::{Client, NoTls, Row};

use crate::domain::error::DomainError;
use crate::domain::model::workstations::{Workstation, WorkstationId};
use crate::domain::port::workstations::WorkstationRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error};

pub struct PostgresWorkstationRepository {
    client: Mutex<Client>,
}

impl PostgresWorkstationRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL postes impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl WorkstationRepository for PostgresWorkstationRepository {
    fn next_id(&mut self) -> Result<WorkstationId, DomainError> {
        let mut client = lock_client(&self.client, "postgres workstations client lock")?;
        let row = client
            .query_one(
                "SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_workstations",
                &[],
            )
            .map_err(|error| map_query_error("next workstation id query", error))?;
        Ok(WorkstationId(row.get::<_, i64>("next_id") as u64))
    }

    fn save(&mut self, workstation: Workstation) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres workstations client lock")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_workstations (id, name)
                VALUES ($1, $2)
                ON CONFLICT (id) DO UPDATE
                SET name = EXCLUDED.name
                ",
                &[&(workstation.id().0 as i64), &workstation.name()],
            )
            .map_err(|error| map_query_error("save workstation query", error))?;
        Ok(())
    }

    fn find_by_id(&self, id: WorkstationId) -> Result<Option<Workstation>, DomainError> {
        let mut client = lock_client(&self.client, "postgres workstations client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, name
                FROM cybermanager.cm_workstations
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find workstation by id query", error))?;
        row.map(map_workstation_row).transpose()
    }

    fn find_by_name(&self, name: &str) -> Result<Option<Workstation>, DomainError> {
        let mut client = lock_client(&self.client, "postgres workstations client lock")?;
        let name = name.trim().to_lowercase();
        let row = client
            .query_opt(
                "
                SELECT id, name
                FROM cybermanager.cm_workstations
                WHERE LOWER(name) = $1
                ",
                &[&name],
            )
            .map_err(|error| map_query_error("find workstation by name query", error))?;
        row.map(map_workstation_row).transpose()
    }

    fn search(&self, term: Option<&str>) -> Result<Vec<Workstation>, DomainError> {
        let mut client = lock_client(&self.client, "postgres workstations client lock")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let rows = client
            .query(
                "
                SELECT id, name
                FROM cybermanager.cm_workstations
                WHERE ($1::text IS NULL OR LOWER(name) LIKE '%' || $1 || '%')
                ORDER BY name ASC
                ",
                &[&term],
            )
            .map_err(|error| map_query_error("search workstations query", error))?;
        rows.into_iter().map(map_workstation_row).collect()
    }
}

fn map_workstation_row(row: Row) -> Result<Workstation, DomainError> {
    Workstation::create(
        WorkstationId(row.get::<_, i64>("id") as u64),
        row.get::<_, String>("name"),
    )
    .map_err(DomainError::validation)
}

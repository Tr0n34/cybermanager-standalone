use crate::domain::error::DomainError;
use crate::domain::model::workstations::{Workstation, WorkstationId};

pub trait WorkstationRepository {
    fn next_id(&mut self) -> Result<WorkstationId, DomainError>;
    fn save(&mut self, workstation: Workstation) -> Result<(), DomainError>;
    fn find_by_id(&self, id: WorkstationId) -> Result<Option<Workstation>, DomainError>;
    fn find_by_name(&self, name: &str) -> Result<Option<Workstation>, DomainError>;
    fn search(&self, term: Option<&str>) -> Result<Vec<Workstation>, DomainError>;
}

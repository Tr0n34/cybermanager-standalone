use crate::domain::error::DomainError;
use crate::domain::model::sessions::SessionRecord;

pub trait SessionRepository {
    fn current_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError>;
    fn day_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError>;
    fn period_sessions(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Result<Vec<SessionRecord>, DomainError>;
    fn find_by_id(&self, id: u64) -> Result<Option<SessionRecord>, DomainError>;
    fn delete(&mut self, id: u64) -> Result<Option<SessionRecord>, DomainError>;
    fn update_comment(&mut self, id: u64, comment: &str) -> Result<Option<SessionRecord>, DomainError>;
    fn update_workstation(
        &mut self,
        id: u64,
        workstation_id: Option<u64>,
        workstation_name: Option<&str>,
    ) -> Result<Option<SessionRecord>, DomainError>;
    fn save(&mut self, session: SessionRecord) -> Result<SessionRecord, DomainError>;
    fn next_id(&mut self) -> Result<u64, DomainError>;
}

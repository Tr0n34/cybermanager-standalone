use crate::domain::error::DomainError;
use crate::domain::model::sessions::SessionRecord;
use crate::domain::port::sessions::SessionRepository;

pub struct InMemorySessionRepository {
    next_id: u64,
    sessions: Vec<SessionRecord>,
}

impl Default for InMemorySessionRepository {
    fn default() -> Self {
        Self {
            next_id: 1,
            sessions: vec![],
        }
    }
}

impl SessionRepository for InMemorySessionRepository {
    fn current_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError> {
        let term = term.unwrap_or_default().to_lowercase();
        Ok(self.sessions
            .iter()
            .filter(|session| session.state != "Paye")
            .filter(|session| term.is_empty() || session.customer_name.to_lowercase().contains(&term))
            .cloned()
            .collect())
    }

    fn day_sessions(&self, term: Option<&str>) -> Result<Vec<SessionRecord>, DomainError> {
        let term = term.unwrap_or_default().to_lowercase();
        Ok(self.sessions
            .iter()
            .filter(|session| term.is_empty() || session.customer_name.to_lowercase().contains(&term))
            .cloned()
            .collect())
    }

    fn find_by_id(&self, id: u64) -> Result<Option<SessionRecord>, DomainError> {
        Ok(self.sessions.iter().find(|session| session.id == id).cloned())
    }

    fn delete(&mut self, id: u64) -> Result<Option<SessionRecord>, DomainError> {
        let index = self.sessions.iter().position(|session| session.id == id);
        Ok(index.map(|position| self.sessions.remove(position)))
    }

    fn update_comment(&mut self, id: u64, comment: &str) -> Result<Option<SessionRecord>, DomainError> {
        Ok(self.sessions.iter_mut().find(|session| session.id == id).map(|session| {
            session.comment = comment.to_string();
            session.clone()
        }))
    }

    fn update_workstation(
        &mut self,
        id: u64,
        workstation_id: Option<u64>,
        workstation_name: Option<&str>,
    ) -> Result<Option<SessionRecord>, DomainError> {
        Ok(self.sessions.iter_mut().find(|session| session.id == id).map(|session| {
            session.workstation_id = workstation_id;
            session.workstation_name = workstation_name.map(str::to_string);
            session.clone()
        }))
    }

    fn save(&mut self, session: SessionRecord) -> Result<SessionRecord, DomainError> {
        if let Some(existing) = self.sessions.iter_mut().find(|entry| entry.id == session.id) {
            *existing = session.clone();
            return Ok(session);
        }
        self.sessions.push(session.clone());
        Ok(session)
    }

    fn next_id(&mut self) -> Result<u64, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        Ok(id)
    }
}

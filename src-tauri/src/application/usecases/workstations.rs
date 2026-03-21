use crate::application::commands::workstations::{CreateWorkstationCommand, UpdateWorkstationCommand};
use crate::application::error::ApplicationError;
use crate::application::queries::workstations::SearchWorkstationsQuery;
use crate::application::views::workstations::WorkstationView;
use crate::domain::model::workstations::{Workstation, WorkstationId};
use crate::domain::port::workstations::WorkstationRepository;

pub struct CreateWorkstationUseCase;
pub struct UpdateWorkstationUseCase;
pub struct SearchWorkstationsUseCase;
pub struct GetWorkstationDetailsUseCase;

impl CreateWorkstationUseCase {
    pub fn execute(
        repository: &mut impl WorkstationRepository,
        command: CreateWorkstationCommand,
    ) -> Result<WorkstationView, ApplicationError> {
        if repository
            .find_by_name(&command.name)
            .map_err(ApplicationError::from)?
            .is_some()
        {
            return Err(ApplicationError::conflict("Un poste avec ce nom existe deja."));
        }

        let workstation = Workstation::create(
            repository.next_id().map_err(ApplicationError::from)?,
            command.name,
        )
        .map_err(ApplicationError::validation)?;
        repository.save(workstation.clone()).map_err(ApplicationError::from)?;
        Ok(WorkstationView::from(workstation))
    }
}

impl UpdateWorkstationUseCase {
    pub fn execute(
        repository: &mut impl WorkstationRepository,
        command: UpdateWorkstationCommand,
    ) -> Result<WorkstationView, ApplicationError> {
        let mut workstation = repository
            .find_by_id(WorkstationId(command.id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Poste introuvable."))?;

        let duplicate = repository.find_by_name(&command.name).map_err(ApplicationError::from)?;
        if duplicate.is_some_and(|entry| entry.id().0 != command.id) {
            return Err(ApplicationError::conflict("Un poste avec ce nom existe deja."));
        }

        workstation
            .update_name(command.name)
            .map_err(ApplicationError::validation)?;
        repository.save(workstation.clone()).map_err(ApplicationError::from)?;
        Ok(WorkstationView::from(workstation))
    }
}

impl SearchWorkstationsUseCase {
    pub fn execute(
        repository: &impl WorkstationRepository,
        query: SearchWorkstationsQuery,
    ) -> Result<Vec<WorkstationView>, ApplicationError> {
        Ok(repository
            .search(query.term.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(WorkstationView::from)
            .collect())
    }
}

impl GetWorkstationDetailsUseCase {
    pub fn execute(
        repository: &impl WorkstationRepository,
        id: u64,
    ) -> Result<WorkstationView, ApplicationError> {
        repository
            .find_by_id(WorkstationId(id))
            .map_err(ApplicationError::from)?
            .map(WorkstationView::from)
            .ok_or_else(|| ApplicationError::not_found("Poste introuvable."))
    }
}

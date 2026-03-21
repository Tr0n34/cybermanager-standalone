use crate::application::commands::workstations::{CreateWorkstationCommand, UpdateWorkstationCommand};
use crate::application::queries::workstations::SearchWorkstationsQuery;
use crate::application::views::workstations::WorkstationView;
use crate::tauri::dto::workstations::{
    CreateWorkstationCommandDto, SearchWorkstationsQueryDto, UpdateWorkstationCommandDto,
    WorkstationDto,
};

pub fn to_search_workstations_query(dto: SearchWorkstationsQueryDto) -> SearchWorkstationsQuery {
    SearchWorkstationsQuery { term: dto.term }
}

pub fn to_create_workstation_command(dto: CreateWorkstationCommandDto) -> CreateWorkstationCommand {
    CreateWorkstationCommand { name: dto.name }
}

pub fn to_update_workstation_command(dto: UpdateWorkstationCommandDto) -> UpdateWorkstationCommand {
    UpdateWorkstationCommand {
        id: dto.id,
        name: dto.name,
    }
}

pub fn to_workstation_dto(view: WorkstationView) -> WorkstationDto {
    WorkstationDto {
        id: view.id,
        name: view.name,
    }
}

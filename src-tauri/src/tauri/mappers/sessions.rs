use crate::application::commands::sessions::{
    StartSessionCommand, UpdateSessionCommentCommand, UpdateSessionWorkstationCommand,
};
use crate::application::queries::sessions::SearchSessionsQuery;
use crate::application::views::sessions::SessionView;
use crate::tauri::dto::sessions::{
    SearchSessionsQueryDto, SessionDto, StartSessionCommandDto, UpdateSessionCommentCommandDto,
    UpdateSessionWorkstationCommandDto,
};

pub fn to_search_sessions_query(dto: SearchSessionsQueryDto) -> SearchSessionsQuery {
    SearchSessionsQuery { term: dto.term }
}

pub fn to_start_session_command(dto: StartSessionCommandDto) -> StartSessionCommand {
    StartSessionCommand { customer_name: dto.customer_name, customer_type: dto.customer_type }
}

pub fn to_update_session_comment_command(dto: UpdateSessionCommentCommandDto) -> UpdateSessionCommentCommand {
    UpdateSessionCommentCommand {
        id: dto.id,
        comment: dto.comment,
    }
}

pub fn to_update_session_workstation_command(
    dto: UpdateSessionWorkstationCommandDto,
) -> UpdateSessionWorkstationCommand {
    UpdateSessionWorkstationCommand {
        id: dto.id,
        workstation_id: dto.workstation_id,
    }
}

pub fn to_session_dto(view: SessionView) -> SessionDto {
    SessionDto {
        id: view.id,
        customer_name: view.customer_name,
        customer_email: view.customer_email,
        customer_phone: view.customer_phone,
        customer_type: view.customer_type,
        workstation_id: view.workstation_id,
        workstation_name: view.workstation_name,
        comment: view.comment,
        state: view.state,
        credit_minutes: view.credit_minutes,
        amount_due_cents: view.amount_due_cents,
        consumed_seconds: view.consumed_seconds,
        consumed_minutes: view.consumed_minutes,
        started_at: view.started_at,
        ended_at: view.ended_at,
        paused: view.paused,
    }
}

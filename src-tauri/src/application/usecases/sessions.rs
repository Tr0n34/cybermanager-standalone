use chrono::{Duration, Local, NaiveDateTime};

use crate::application::commands::sessions::{
    StartSessionCommand, UpdateSessionCommentCommand, UpdateSessionWorkstationCommand,
};
use crate::application::error::ApplicationError;
use crate::application::queries::sessions::SearchSessionsQuery;
use crate::application::views::sessions::SessionView;
use crate::domain::model::sales::calculate_connection_price_cents;
use crate::domain::model::sessions::SessionRecord;
use crate::domain::port::customers::CustomerRepository;
use crate::domain::port::sales::SalesRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::domain::port::workstations::WorkstationRepository;

pub struct SearchCurrentSessionsUseCase;
pub struct SearchDaySessionsUseCase;
pub struct StartSessionUseCase;
pub struct PauseSessionUseCase;
pub struct ResumeSessionUseCase;
pub struct StopSessionUseCase;
pub struct PaySessionUseCase;
pub struct DeleteSessionUseCase;
pub struct UpdateSessionCommentUseCase;
pub struct UpdateSessionWorkstationUseCase;

impl SearchCurrentSessionsUseCase {
    pub fn execute(
        repository: &impl SessionRepository,
        sales_repository: &impl SalesRepository,
        query: SearchSessionsQuery,
    ) -> Result<Vec<SessionView>, ApplicationError> {
        Ok(repository
            .current_sessions(query.term.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(|mut session| {
                if session.ended_at.is_some() && session.state != "Paye" {
                    session.state = "Terminee".to_string();
                    session.paused = false;
                }
                session.consumed_seconds = compute_consumed_seconds(&session);
                session.consumed_minutes = consumed_minutes_from_seconds(session.consumed_seconds);
                session.amount_due_cents = compute_amount_due_cents(&session, sales_repository)?;
                Ok(SessionView::from(session))
            })
            .collect::<Result<Vec<_>, ApplicationError>>()?)
    }
}

impl SearchDaySessionsUseCase {
    pub fn execute(
        repository: &impl SessionRepository,
        query: SearchSessionsQuery,
    ) -> Result<Vec<SessionView>, ApplicationError> {
        Ok(repository
            .day_sessions(query.term.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(SessionView::from)
            .collect())
    }
}

impl StartSessionUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        customers: &impl CustomerRepository,
        command: StartSessionCommand,
    ) -> Result<SessionView, ApplicationError> {
        if command.customer_name.trim().is_empty() {
            return Err(ApplicationError::validation("Le client est requis."));
        }
        if repository
            .current_sessions(None)
            .map_err(ApplicationError::from)?
            .into_iter()
            .any(|session| session.customer_name.eq_ignore_ascii_case(command.customer_name.trim()))
        {
            return Err(ApplicationError::validation(
                "Ce client a deja une session en cours.",
            ));
        }

        let customer_type = command.customer_type.trim().to_uppercase();
        let resolved_credit_minutes = if customer_type == "SUBSCRIBER" {
            let customer = customers
                .find_by_name(command.customer_name.trim())
                .map_err(ApplicationError::from)?
                .ok_or_else(|| ApplicationError::not_found("Client abonne introuvable."))?;
            customer.remaining_minutes()
        } else {
            0
        };
        let session = SessionRecord {
            id: repository.next_id().map_err(ApplicationError::from)?,
            customer_name: command.customer_name.trim().to_string(),
            customer_email: None,
            customer_phone: None,
            customer_type: customer_type.clone(),
            workstation_id: None,
            workstation_name: None,
            comment: String::new(),
            state: "En cours".to_string(),
            credit_minutes: resolved_credit_minutes,
            amount_due_cents: 0,
            consumed_seconds: 0,
            consumed_minutes: 0,
            started_at: now_label(),
            ended_at: None,
            paused: false,
        };
        Ok(SessionView::from(
            repository.save(session).map_err(ApplicationError::from)?,
        ))
    }
}

fn update_session_state(
    repository: &mut impl SessionRepository,
    sales_repository: &impl SalesRepository,
    id: u64,
    state: &str,
    paused: bool,
    ended_at: Option<String>,
) -> Result<SessionView, ApplicationError> {
    let mut session = repository
        .find_by_id(id)
        .map_err(ApplicationError::from)?
        .ok_or_else(|| ApplicationError::not_found("Session introuvable."))?;

    if session.ended_at.is_some() && state != "Paye" {
        session.state = "Terminee".to_string();
        session.paused = false;
        session.consumed_seconds = compute_consumed_seconds(&session);
        session.consumed_minutes = consumed_minutes_from_seconds(session.consumed_seconds);
        session.amount_due_cents = compute_amount_due_cents(&session, sales_repository)?;
        return Ok(SessionView::from(
            repository.save(session).map_err(ApplicationError::from)?,
        ));
    }

    session.state = state.to_string();
    session.paused = paused;

    if state == "Pause" {
        session.consumed_seconds = compute_consumed_seconds(&session);
        session.consumed_minutes = consumed_minutes_from_seconds(session.consumed_seconds);
        session.amount_due_cents = compute_amount_due_cents(&session, sales_repository)?;
    }

    if state == "En cours" {
        session.started_at = started_at_from_consumed_seconds(session.consumed_seconds);
    }

    if let Some(ended_at_label) = ended_at {
        session.ended_at = Some(ended_at_label);
        session.consumed_seconds = compute_consumed_seconds(&session);
        session.consumed_minutes = consumed_minutes_from_seconds(session.consumed_seconds);
        session.amount_due_cents = if state == "Paye" {
            0
        } else {
            compute_amount_due_cents(&session, sales_repository)?
        };
    }

    Ok(SessionView::from(
        repository.save(session).map_err(ApplicationError::from)?,
    ))
}

impl PauseSessionUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        sales_repository: &impl SalesRepository,
        id: u64,
    ) -> Result<SessionView, ApplicationError> {
        update_session_state(repository, sales_repository, id, "Pause", true, None)
    }
}

impl ResumeSessionUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        sales_repository: &impl SalesRepository,
        id: u64,
    ) -> Result<SessionView, ApplicationError> {
        update_session_state(repository, sales_repository, id, "En cours", false, None)
    }
}

impl StopSessionUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        sales_repository: &impl SalesRepository,
        id: u64,
    ) -> Result<SessionView, ApplicationError> {
        update_session_state(repository, sales_repository, id, "Terminee", false, Some(now_label()))
    }
}

impl PaySessionUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        sales_repository: &impl SalesRepository,
        customers: &mut impl CustomerRepository,
        id: u64,
    ) -> Result<SessionView, ApplicationError> {
        let view = update_session_state(
            repository,
            sales_repository,
            id,
            "Paye",
            false,
            Some(now_label()),
        )?;
        if let Some(mut customer) = customers
            .find_by_name(&view.customer_name)
            .map_err(ApplicationError::from)?
        {
            let consumed_minutes = ((view.consumed_seconds as f64) / 60.0).ceil() as i32;
            customer.consume_minutes(consumed_minutes);
            customers.save(customer).map_err(ApplicationError::from)?;
        }
        Ok(view)
    }
}

impl DeleteSessionUseCase {
    pub fn execute(repository: &mut impl SessionRepository, id: u64) -> Result<SessionView, ApplicationError> {
        repository
            .delete(id)
            .map_err(ApplicationError::from)?
            .map(SessionView::from)
            .ok_or_else(|| ApplicationError::not_found("Session introuvable."))
    }
}

impl UpdateSessionCommentUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        command: UpdateSessionCommentCommand,
    ) -> Result<SessionView, ApplicationError> {
        repository
            .update_comment(command.id, command.comment.trim())
            .map_err(ApplicationError::from)?
            .map(SessionView::from)
            .ok_or_else(|| ApplicationError::not_found("Session introuvable."))
    }
}

impl UpdateSessionWorkstationUseCase {
    pub fn execute(
        repository: &mut impl SessionRepository,
        workstations: &impl WorkstationRepository,
        command: UpdateSessionWorkstationCommand,
    ) -> Result<SessionView, ApplicationError> {
        let resolved_workstation = match command.workstation_id {
            Some(workstation_id) => Some(
                workstations
                    .find_by_id(crate::domain::model::workstations::WorkstationId(workstation_id))
                    .map_err(ApplicationError::from)?
                    .ok_or_else(|| ApplicationError::not_found("Poste introuvable."))?,
            ),
            None => None,
        };

        repository
            .update_workstation(
                command.id,
                resolved_workstation.as_ref().map(|entry| entry.id().0),
                resolved_workstation.as_ref().map(|entry| entry.name()),
            )
            .map_err(ApplicationError::from)?
            .map(SessionView::from)
            .ok_or_else(|| ApplicationError::not_found("Session introuvable."))
    }
}

fn compute_consumed_seconds(session: &SessionRecord) -> u32 {
    if session.paused || session.ended_at.is_some() {
        return session
            .consumed_seconds
            .max(elapsed_seconds_since(&session.started_at));
    }

    session
        .consumed_seconds
        .max(elapsed_seconds_since(&session.started_at))
}

fn consumed_minutes_from_seconds(consumed_seconds: u32) -> u32 {
    consumed_seconds / 60
}

fn elapsed_seconds_since(value: &str) -> u32 {
    parse_datetime(value)
        .map(|start| {
            let now = Local::now().naive_local();
            now.signed_duration_since(start).num_seconds().max(0) as u32
        })
        .unwrap_or(0)
}

fn compute_amount_due_cents(
    session: &SessionRecord,
    sales_repository: &impl SalesRepository,
) -> Result<u64, ApplicationError> {
    let consumed_minutes = ((session.consumed_seconds as f64) / 60.0).ceil() as i32;
    let session_credit_minutes = session.credit_minutes.max(0);
    let overflow_minutes = (consumed_minutes - session_credit_minutes).max(0);

    if overflow_minutes == 0 {
        return Ok(0);
    }

    let pricing_rules = sales_repository.pricing_rules().map_err(ApplicationError::from)?;
    if pricing_rules.is_empty() {
        return Err(ApplicationError::pricing_not_configured(
            "Aucun tarif de connexion n'est declare. Configurez la grille tarifaire avant de poursuivre.",
        ));
    }

    calculate_connection_price_cents(&pricing_rules, overflow_minutes as u64).ok_or_else(|| {
            ApplicationError::pricing_not_configured(
                "La grille tarifaire ne couvre pas cette duree de connexion. Completez les paliers avant de poursuivre.",
            )
        })
}

fn parse_datetime(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M:%S")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M").ok())
}

fn now_label() -> String {
    Local::now().format("%d/%m/%Y %H:%M:%S").to_string()
}

fn started_at_from_consumed_seconds(consumed_seconds: u32) -> String {
    (Local::now() - Duration::seconds(consumed_seconds as i64))
        .format("%d/%m/%Y %H:%M:%S")
        .to_string()
}

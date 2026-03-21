use chrono::{Duration, Local, NaiveDate, NaiveDateTime};

use crate::application::error::ApplicationError;
use crate::application::queries::reporting::{SearchReportingCustomersQuery, SearchWorkstationOccupancyQuery};
use crate::application::views::monitoring::{
    MonitoringSaleEventView, MonitoringSessionEventView,
};
use crate::application::views::reporting::{
    ReportingCustomerDetailView, ReportingCustomerView, WorkstationOccupancyItemView,
    WorkstationOccupancyView,
};
use crate::domain::port::reporting::ReportingRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::domain::port::workstations::WorkstationRepository;

pub struct SearchReportingCustomersUseCase;
pub struct GetReportingCustomerDetailUseCase;
pub struct SearchWorkstationOccupancyUseCase;

impl SearchReportingCustomersUseCase {
    pub fn execute(
        repository: &impl ReportingRepository,
        query: SearchReportingCustomersQuery,
    ) -> Vec<ReportingCustomerView> {
        repository
            .customers(
                query.start_date.as_deref(),
                query.end_date.as_deref(),
                query.term.as_deref(),
            )
            .into_iter()
            .map(ReportingCustomerView::from)
            .collect()
    }
}

impl GetReportingCustomerDetailUseCase {
    pub fn execute(
        repository: &impl ReportingRepository,
        customer_id: u64,
        start_date: Option<String>,
        end_date: Option<String>,
    ) -> Option<ReportingCustomerDetailView> {
        repository
            .customer_detail(customer_id, start_date.as_deref(), end_date.as_deref())
            .map(|(sales, sessions, collected, debt)| ReportingCustomerDetailView {
                sales: sales.into_iter().map(MonitoringSaleEventView::from).collect(),
                sessions: sessions
                    .into_iter()
                    .map(MonitoringSessionEventView::from)
                    .collect(),
                total_collected_cents: collected,
                total_debt_created_cents: debt,
            })
    }
}

impl SearchWorkstationOccupancyUseCase {
    pub fn execute(
        sessions: &impl SessionRepository,
        workstations: &impl WorkstationRepository,
        query: SearchWorkstationOccupancyQuery,
    ) -> Result<WorkstationOccupancyView, ApplicationError> {
        if query.open_hours_per_day <= 0.0 {
            return Err(ApplicationError::validation(
                "Le nombre d'heures d'ouverture par jour doit etre strictement positif.",
            ));
        }

        let today = Local::now().date_naive();
        let start_date = parse_date_or_default(query.start_date.as_deref(), today)?;
        let end_date = parse_date_or_default(query.end_date.as_deref(), today)?;
        if end_date < start_date {
            return Err(ApplicationError::validation(
                "La date de fin doit etre posterieure ou egale a la date de debut.",
            ));
        }

        let days_count = (end_date - start_date).num_days() as u32 + 1;
        let available_seconds_per_workstation =
            (query.open_hours_per_day * 3600.0 * f64::from(days_count)).max(0.0);
        let period_end_exclusive = end_date
            .checked_add_signed(Duration::days(1))
            .ok_or_else(|| ApplicationError::validation("Plage de dates invalide."))?
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| ApplicationError::validation("Plage de dates invalide."))?;
        let period_start = start_date
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| ApplicationError::validation("Plage de dates invalide."))?;

        let sessions = sessions
            .period_sessions(
                Some(&start_date.format("%Y-%m-%d").to_string()),
                Some(&end_date.format("%Y-%m-%d").to_string()),
            )
            .map_err(ApplicationError::from)?;
        let workstations = workstations.search(None).map_err(ApplicationError::from)?;

        let items = workstations
            .into_iter()
            .map(|workstation| {
                let occupied_seconds = sessions
                    .iter()
                    .filter(|session| session.workstation_id == Some(workstation.id().0))
                    .map(|session| overlapped_seconds(session, period_start, period_end_exclusive))
                    .sum::<u64>();
                let occupied_hours = occupied_seconds as f64 / 3600.0;
                let occupancy_rate_percent = if available_seconds_per_workstation > 0.0 {
                    (occupied_seconds as f64 / available_seconds_per_workstation) * 100.0
                } else {
                    0.0
                };

                WorkstationOccupancyItemView {
                    workstation_id: workstation.id().0,
                    workstation_name: workstation.name().to_string(),
                    occupied_seconds,
                    occupied_hours,
                    occupancy_rate_percent,
                }
            })
            .collect::<Vec<_>>();

        let total_occupied_seconds = items.iter().map(|item| item.occupied_seconds).sum::<u64>();
        let total_capacity_seconds = available_seconds_per_workstation * items.len() as f64;
        let total_occupancy_rate_percent = if total_capacity_seconds > 0.0 {
            (total_occupied_seconds as f64 / total_capacity_seconds) * 100.0
        } else {
            0.0
        };

        Ok(WorkstationOccupancyView {
            start_date: start_date.format("%Y-%m-%d").to_string(),
            end_date: end_date.format("%Y-%m-%d").to_string(),
            days_count,
            open_hours_per_day: query.open_hours_per_day,
            total_occupied_seconds,
            total_occupied_hours: total_occupied_seconds as f64 / 3600.0,
            total_occupancy_rate_percent,
            items,
        })
    }
}

fn parse_date_or_default(value: Option<&str>, default: NaiveDate) -> Result<NaiveDate, ApplicationError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(default);
    };

    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|error| ApplicationError::validation(format!("Date d'occupation invalide `{value}`: {error}")))
}

fn overlapped_seconds(
    session: &crate::domain::model::sessions::SessionRecord,
    period_start: NaiveDateTime,
    period_end_exclusive: NaiveDateTime,
) -> u64 {
    let session_start = parse_session_datetime(&session.started_at);
    let session_end = session
        .ended_at
        .as_deref()
        .map(parse_session_datetime)
        .unwrap_or_else(|| Local::now().naive_local());

    let overlap_start = session_start.max(period_start);
    let overlap_end = session_end.min(period_end_exclusive);
    if overlap_end <= overlap_start {
        0
    } else {
        (overlap_end - overlap_start).num_seconds().max(0) as u64
    }
}

fn parse_session_datetime(value: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M"))
        .unwrap_or_else(|_| Local::now().naive_local())
}

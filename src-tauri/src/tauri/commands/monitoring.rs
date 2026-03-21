use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use tauri::State;

use crate::application::error::ApplicationError;
use crate::domain::model::sales::{DebtRecord, SaleRecord};
use crate::domain::model::sessions::SessionRecord;
use crate::domain::port::customers::CustomerRepository;
use crate::domain::port::sales::SalesRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::tauri::dto::monitoring::{
    MonitoringCustomerDetailDto, MonitoringCustomerDto, MonitoringSaleEventDto,
    MonitoringSessionEventDto, SearchMonitoringCustomersQueryDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_monitoring_customers(
    state: State<'_, AppState>,
    query: SearchMonitoringCustomersQueryDto,
) -> Result<Vec<MonitoringCustomerDto>, TransportErrorDto> {
    let customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let sales = state.sales_repository().map_err(to_transport_error_dto)?;
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;

    build_monitoring_customers(&*customers, &*sales, &*sessions, query).map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_monitoring_customer_detail(
    state: State<'_, AppState>,
    customer_id: u64,
    customer_name: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<MonitoringCustomerDetailDto, TransportErrorDto> {
    let customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let sales = state.sales_repository().map_err(to_transport_error_dto)?;
    let sessions = state.sessions_repository().map_err(to_transport_error_dto)?;

    build_monitoring_customer_detail(
        &*customers,
        &*sales,
        &*sessions,
        customer_id,
        customer_name,
        start_date,
        end_date,
    )
        .map_err(to_transport_error_dto)?
        .ok_or_else(|| to_transport_error_dto(ApplicationError::not_found("Detail monitoring introuvable.")))
}

fn build_monitoring_customers(
    customers: &impl CustomerRepository,
    sales: &impl SalesRepository,
    sessions: &impl SessionRepository,
    query: SearchMonitoringCustomersQueryDto,
) -> Result<Vec<MonitoringCustomerDto>, ApplicationError> {
    let period = resolve_period(query.start_date.as_deref(), query.end_date.as_deref())?;
    let term = query.term.unwrap_or_default().trim().to_lowercase();
    let known_customers = customers.search(None, None).map_err(ApplicationError::from)?;
    let period_sessions = sessions_in_period(sessions, &period)?;
    let period_sales = sales_in_period(sales, &period)?;
    let period_debts = sales
        .debts_of_period(Some(&period.start.to_string()), Some(&period.end.to_string()), None)
        .map_err(ApplicationError::from)?;

    Ok(collect_monitoring_customer_names(&period_sessions, &period_sales, &period_debts)
        .into_iter()
        .filter_map(|customer_name| {
            let customer = known_customers
                .iter()
                .find(|entry| entry.full_name().eq_ignore_ascii_case(&customer_name));
            let matching_sessions = find_sessions_for_customer(&period_sessions, &customer_name);
            let matching_sales = find_sales_for_customer(&period_sales, &customer_name);
            let matching_debts = find_debts_for_customer(&period_debts, &customer_name);

            if matching_sessions.is_empty() && matching_sales.is_empty() && matching_debts.is_empty() {
                return None;
            }

            let consumed_minutes = matching_sessions
                .iter()
                .map(|session| session.consumed_minutes)
                .sum::<u32>();
            let purchases_total_cents = matching_sales.iter().map(|sale| sale.amount_cents).sum::<u64>();
            let debt_total_cents = matching_debts.iter().map(|debt| debt.amount_cents).sum::<u64>();
            let collected_total_cents = matching_sales
                .iter()
                .filter(|sale| !sale.debt_created)
                .map(|sale| sale.amount_cents)
                .sum::<u64>();
            let current_session = matching_sessions
                .iter()
                .max_by_key(|session| parse_session_datetime(&session.started_at).unwrap_or_else(default_datetime));
            let remaining_minutes = current_session
                .map(|session| session.credit_minutes.max(0))
                .or_else(|| customer.map(|entry| entry.remaining_minutes().max(0)))
                .unwrap_or(0);
            let state = current_session
                .map(|session| {
                    if session.paused {
                        "Pause".to_string()
                    } else {
                        session.state.clone()
                    }
                })
                .unwrap_or_else(|| {
                    if debt_total_cents > 0 {
                        "Dette".to_string()
                    } else {
                        "Cloture".to_string()
                    }
                });
            let customer_type = current_session
                .map(|session| session.customer_type.clone())
                .or_else(|| customer.map(|entry| entry.customer_type().as_str().to_string()))
                .unwrap_or_else(|| "WALK_IN".to_string());
            let customer_id = customer
                .map(|entry| entry.id().0)
                .unwrap_or_else(|| synthetic_monitoring_customer_id(&customer_name));

            Some(MonitoringCustomerDto {
                id: customer_id,
                name: customer_name,
                customer_type,
                remaining_minutes,
                consumed_minutes,
                purchases_total_cents,
                debt_total_cents,
                collected_total_cents,
                state,
            })
        })
        .filter(|customer| term.is_empty() || customer.name.to_lowercase().contains(&term))
        .collect())
}

fn build_monitoring_customer_detail(
    customers: &impl CustomerRepository,
    sales: &impl SalesRepository,
    sessions: &impl SessionRepository,
    customer_id: u64,
    customer_name: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<Option<MonitoringCustomerDetailDto>, ApplicationError> {
    let period = resolve_period(start_date.as_deref(), end_date.as_deref())?;
    let period_sessions = sessions_in_period(sessions, &period)?;
    let period_sales = sales_in_period(sales, &period)?;
    let period_debts = sales
        .debts_of_period(Some(&period.start.to_string()), Some(&period.end.to_string()), None)
        .map_err(ApplicationError::from)?;
    let customer_name = resolve_monitoring_customer_name(
        customers,
        &period_sessions,
        &period_sales,
        &period_debts,
        customer_id,
        customer_name.as_deref(),
    )?;
    let Some(customer_name) = customer_name else {
        return Ok(None);
    };
    let matching_sessions = find_sessions_for_customer(&period_sessions, &customer_name);
    let matching_sales = find_sales_for_customer(&period_sales, &customer_name);
    let matching_debts = find_debts_for_customer(&period_debts, &customer_name);

    let mut session_events = matching_sessions
        .iter()
        .map(|session| MonitoringSessionEventDto {
            started_at: session.started_at.clone(),
            stopped_at: session.ended_at.clone().unwrap_or_default(),
            label: session_label(session),
            comment: session.comment.clone(),
            sales: matching_sales
                .iter()
                .filter(|sale| sale.session_id == Some(session.id))
                .map(|sale| MonitoringSaleEventDto {
                    label: sale.label.clone(),
                    quantity: 1,
                    price_cents: sale.amount_cents,
                    created_at: sale.created_at.clone(),
                    debt_linked: sale.debt_created,
                })
                .collect(),
        })
        .collect::<Vec<_>>();

    session_events.sort_by_key(|session| parse_session_datetime(&session.started_at).unwrap_or_else(default_datetime));
    session_events.reverse();

    let total_collected_cents = matching_sales
        .iter()
        .filter(|sale| !sale.debt_created)
        .map(|sale| sale.amount_cents)
        .sum::<u64>();
    let total_debt_created_cents = matching_debts.iter().map(|debt| debt.amount_cents).sum::<u64>();
    let all_sales = matching_sales
        .iter()
        .map(|sale| MonitoringSaleEventDto {
            label: sale.label.clone(),
            quantity: 1,
            price_cents: sale.amount_cents,
            created_at: sale.created_at.clone(),
            debt_linked: sale.debt_created,
        })
        .collect::<Vec<_>>();

    Ok(Some(MonitoringCustomerDetailDto {
        sales: all_sales,
        sessions: session_events,
        total_collected_cents,
        total_debt_created_cents,
    }))
}

struct MonitoringPeriod {
    start: NaiveDate,
    end: NaiveDate,
}

fn resolve_period(start_date: Option<&str>, end_date: Option<&str>) -> Result<MonitoringPeriod, ApplicationError> {
    let today = Local::now().date_naive();
    let start = parse_iso_date(start_date).unwrap_or(today);
    let mut end = parse_iso_date(end_date).unwrap_or_else(|| start + Duration::days(1));
    if end <= start {
        end = start + Duration::days(1);
    }
    Ok(MonitoringPeriod { start, end })
}

fn parse_iso_date(value: Option<&str>) -> Option<NaiveDate> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
}

fn sessions_in_period(
    sessions: &impl SessionRepository,
    period: &MonitoringPeriod,
) -> Result<Vec<SessionRecord>, ApplicationError> {
    Ok(sessions
        .day_sessions(None)
        .map_err(ApplicationError::from)?
        .into_iter()
        .filter(|session| session_intersects_period(session, period))
        .collect())
}

fn sales_in_period(
    sales: &impl SalesRepository,
    period: &MonitoringPeriod,
) -> Result<Vec<SaleRecord>, ApplicationError> {
    let mut collected = Vec::new();
    let mut date = period.start;
    while date < period.end {
        collected.extend(
            sales
                .sales_of_day(Some(&date.to_string()), None, None)
                .map_err(ApplicationError::from)?,
        );
        date += Duration::days(1);
    }
    Ok(collected)
}

fn parse_session_datetime(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M"))
        .ok()
}

fn default_datetime() -> NaiveDateTime {
    Local::now().naive_local()
}

fn session_intersects_period(session: &SessionRecord, period: &MonitoringPeriod) -> bool {
    let started_at = parse_session_datetime(&session.started_at).unwrap_or_else(default_datetime);
    let ended_at = session
        .ended_at
        .as_deref()
        .and_then(|value| parse_session_datetime(value))
        .unwrap_or(started_at);
    started_at.date() < period.end && ended_at.date() >= period.start
}

fn session_label(session: &SessionRecord) -> String {
    if session.paused {
        "Session en pause".to_string()
    } else if session.ended_at.is_some() {
        "Session terminee".to_string()
    } else {
        "Session en cours".to_string()
    }
}

fn find_sessions_for_customer<'a>(
    sessions: &'a [SessionRecord],
    customer_name: &str,
) -> Vec<&'a SessionRecord> {
    sessions
        .iter()
        .filter(|session| session.customer_name.eq_ignore_ascii_case(customer_name))
        .collect()
}

fn find_sales_for_customer<'a>(sales: &'a [SaleRecord], customer_name: &str) -> Vec<&'a SaleRecord> {
    sales
        .iter()
        .filter(|sale| sale.customer_name.eq_ignore_ascii_case(customer_name))
        .collect()
}

fn find_debts_for_customer<'a>(debts: &'a [DebtRecord], customer_name: &str) -> Vec<&'a DebtRecord> {
    debts
        .iter()
        .filter(|debt| debt.customer_name.eq_ignore_ascii_case(customer_name))
        .collect()
}

fn collect_monitoring_customer_names(
    sessions: &[SessionRecord],
    sales: &[SaleRecord],
    debts: &[DebtRecord],
) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();

    for name in sessions
        .iter()
        .map(|session| session.customer_name.as_str())
        .chain(sales.iter().map(|sale| sale.customer_name.as_str()))
        .chain(debts.iter().map(|debt| debt.customer_name.as_str()))
    {
        let normalized = name.trim().to_lowercase();
        if normalized.is_empty() || !seen.insert(normalized) {
            continue;
        }
        names.push(name.trim().to_string());
    }

    names
}

fn synthetic_monitoring_customer_id(customer_name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    customer_name.trim().to_lowercase().hash(&mut hasher);
    (1_u64 << 63) | (hasher.finish() & !(1_u64 << 63))
}

fn resolve_monitoring_customer_name(
    customers: &impl CustomerRepository,
    period_sessions: &[SessionRecord],
    period_sales: &[SaleRecord],
    period_debts: &[DebtRecord],
    customer_id: u64,
    customer_name: Option<&str>,
) -> Result<Option<String>, ApplicationError> {
    if let Some(customer_name) = customer_name.map(str::trim).filter(|value| !value.is_empty()) {
        return Ok(Some(customer_name.to_string()));
    }

    if let Some(customer) = customers
        .find_by_id(crate::domain::model::customers::CustomerId(customer_id))
        .map_err(ApplicationError::from)?
    {
        return Ok(Some(customer.full_name().to_string()));
    }

    Ok(collect_monitoring_customer_names(period_sessions, period_sales, period_debts)
        .into_iter()
        .find(|name| synthetic_monitoring_customer_id(name) == customer_id))
}

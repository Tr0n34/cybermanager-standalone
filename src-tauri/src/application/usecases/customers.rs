use crate::application::commands::customers::{CreateCustomerCommand, UpdateCustomerCommand};
use crate::application::error::ApplicationError;
use crate::application::queries::customers::SearchCustomersQuery;
use crate::application::views::customers::{CustomerDetailsView, CustomerSummaryView};
use crate::domain::model::customers::{Customer, CustomerId, CustomerType};
use crate::domain::model::subscriptions::SubscriptionOfferId;
use crate::domain::port::customers::CustomerRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::domain::port::subscriptions::SubscriptionOfferRepository;

pub struct CreateCustomerUseCase;
pub struct UpdateCustomerUseCase;
pub struct SearchCustomersUseCase;
pub struct GetCustomerDetailsUseCase;

impl CreateCustomerUseCase {
    pub fn execute(
        customers: &mut impl CustomerRepository,
        subscriptions: &impl SubscriptionOfferRepository,
        command: CreateCustomerCommand,
    ) -> Result<CustomerDetailsView, ApplicationError> {
        let customer_type =
            CustomerType::parse(&command.customer_type).map_err(ApplicationError::validation)?;
        let remaining_minutes =
            resolve_initial_credit_minutes(subscriptions, customer_type, command.subscription_offer_id)?;
        let customer = Customer::create(
            customers.next_id().map_err(ApplicationError::from)?,
            command.full_name,
            command.email,
            command.phone,
            customer_type,
            None,
            remaining_minutes,
        )
        .map_err(ApplicationError::validation)?;
        customers.save(customer.clone()).map_err(ApplicationError::from)?;
        Ok(CustomerDetailsView::from(customer))
    }
}

impl UpdateCustomerUseCase {
    pub fn execute(
        customers: &mut impl CustomerRepository,
        subscriptions: &impl SubscriptionOfferRepository,
        command: UpdateCustomerCommand,
    ) -> Result<CustomerDetailsView, ApplicationError> {
        let customer_type =
            CustomerType::parse(&command.customer_type).map_err(ApplicationError::validation)?;
        let mut customer = customers
            .find_by_id(CustomerId(command.id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Client introuvable."))?;
        let remaining_minutes = resolve_updated_credit_minutes(
            subscriptions,
            &customer,
            customer_type,
            command.subscription_offer_id,
        )?;
        customer
            .update(
                command.full_name,
                command.email,
                command.phone,
                customer_type,
                None,
                remaining_minutes,
            )
            .map_err(ApplicationError::validation)?;
        customers.save(customer.clone()).map_err(ApplicationError::from)?;
        Ok(CustomerDetailsView::from(customer))
    }
}

impl SearchCustomersUseCase {
    pub fn execute(
        repository: &mut impl CustomerRepository,
        sessions: &impl SessionRepository,
        query: SearchCustomersQuery,
    ) -> Result<Vec<CustomerSummaryView>, ApplicationError> {
        sync_session_subscribers(repository, sessions)?;

        let customer_type = query
            .customer_type
            .as_deref()
            .map(CustomerType::parse)
            .transpose()
            .map_err(ApplicationError::validation)?;

        Ok(repository
            .search(query.term.as_deref(), customer_type)
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(CustomerSummaryView::from)
            .collect())
    }
}

impl GetCustomerDetailsUseCase {
    pub fn execute(
        repository: &impl CustomerRepository,
        id: u64,
    ) -> Result<CustomerDetailsView, ApplicationError> {
        repository
            .find_by_id(CustomerId(id))
            .map_err(ApplicationError::from)?
            .map(CustomerDetailsView::from)
            .ok_or_else(|| ApplicationError::not_found("Client introuvable."))
    }
}

fn resolve_initial_credit_minutes(
    subscriptions: &impl SubscriptionOfferRepository,
    customer_type: CustomerType,
    subscription_offer_id: Option<u64>,
) -> Result<i32, ApplicationError> {
    match customer_type {
        CustomerType::WalkIn => Ok(0),
        CustomerType::Subscriber => {
            let offer_id = subscription_offer_id.ok_or_else(|| {
                ApplicationError::validation("Un abonne doit etre associe a une offre initiale.")
            })?;
            subscriptions
                .find_by_id(SubscriptionOfferId(offer_id))
                .map_err(ApplicationError::from)?
                .map(|offer| i32::try_from(offer.included_minutes()).unwrap_or(i32::MAX))
                .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))
        }
    }
}

fn resolve_updated_credit_minutes(
    subscriptions: &impl SubscriptionOfferRepository,
    customer: &Customer,
    customer_type: CustomerType,
    subscription_offer_id: Option<u64>,
) -> Result<i32, ApplicationError> {
    match customer_type {
        CustomerType::WalkIn => Ok(0),
        CustomerType::Subscriber => {
            if let Some(offer_id) = subscription_offer_id {
                subscriptions
                    .find_by_id(SubscriptionOfferId(offer_id))
                    .map_err(ApplicationError::from)?
                    .map(|offer| i32::try_from(offer.included_minutes()).unwrap_or(i32::MAX))
                    .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))
            } else {
                Ok(customer.remaining_minutes().max(0))
            }
        }
    }
}

fn sync_session_subscribers(
    customers: &mut impl CustomerRepository,
    sessions: &impl SessionRepository,
) -> Result<(), ApplicationError> {
    let sessions = sessions.day_sessions(None).map_err(ApplicationError::from)?;

    for session in sessions {
        let has_subscription_credit = session.credit_minutes > 0 || session.customer_type.eq_ignore_ascii_case("SUBSCRIBER");
        if !has_subscription_credit || session.customer_name.trim().is_empty() {
            continue;
        }

        if customers
            .find_by_name(&session.customer_name)
            .map_err(ApplicationError::from)?
            .is_some()
        {
            continue;
        }

        let customer = Customer::create(
            customers.next_id().map_err(ApplicationError::from)?,
            session.customer_name,
            None,
            None,
            CustomerType::Subscriber,
            None,
            session.credit_minutes.max(0),
        )
        .map_err(ApplicationError::validation)?;
        customers.save(customer).map_err(ApplicationError::from)?;
    }

    Ok(())
}

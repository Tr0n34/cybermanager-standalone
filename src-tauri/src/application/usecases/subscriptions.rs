use crate::application::commands::subscriptions::{
    CreateSubscriptionOfferCommand, UpdateSubscriptionOfferCommand,
};
use crate::application::error::ApplicationError;
use crate::application::queries::subscriptions::SearchSubscriptionOffersQuery;
use crate::application::views::subscriptions::SubscriptionOfferView;
use crate::domain::model::subscriptions::{
    SubscriptionOffer, SubscriptionOfferId, SubscriptionOfferStatus,
};
use crate::domain::port::subscriptions::SubscriptionOfferRepository;

pub struct CreateSubscriptionOfferUseCase;
pub struct UpdateSubscriptionOfferUseCase;
pub struct EnableSubscriptionOfferUseCase;
pub struct DisableSubscriptionOfferUseCase;
pub struct DeleteSubscriptionOfferUseCase;
pub struct SearchSubscriptionOffersUseCase;
pub struct GetSubscriptionOfferDetailsUseCase;

impl CreateSubscriptionOfferUseCase {
    pub fn execute(
        repository: &mut impl SubscriptionOfferRepository,
        command: CreateSubscriptionOfferCommand,
    ) -> Result<SubscriptionOfferView, ApplicationError> {
        let offer = SubscriptionOffer::create(
            repository.next_id().map_err(ApplicationError::from)?,
            command.name,
            command.price_cents,
            command.included_minutes,
            command.vat_rate_percent,
        )
        .map_err(ApplicationError::validation)?;
        repository.save(offer.clone()).map_err(ApplicationError::from)?;
        Ok(SubscriptionOfferView::from(offer))
    }
}

impl UpdateSubscriptionOfferUseCase {
    pub fn execute(
        repository: &mut impl SubscriptionOfferRepository,
        command: UpdateSubscriptionOfferCommand,
    ) -> Result<SubscriptionOfferView, ApplicationError> {
        let mut offer = repository
            .find_by_id(SubscriptionOfferId(command.id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))?;
        offer
            .update(
                command.name,
                command.price_cents,
                command.included_minutes,
                command.vat_rate_percent,
            )
            .map_err(ApplicationError::validation)?;
        repository.save(offer.clone()).map_err(ApplicationError::from)?;
        Ok(SubscriptionOfferView::from(offer))
    }
}

impl EnableSubscriptionOfferUseCase {
    pub fn execute(
        repository: &mut impl SubscriptionOfferRepository,
        id: u64,
    ) -> Result<SubscriptionOfferView, ApplicationError> {
        let mut offer = repository
            .find_by_id(SubscriptionOfferId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))?;
        offer.enable();
        repository.save(offer.clone()).map_err(ApplicationError::from)?;
        Ok(SubscriptionOfferView::from(offer))
    }
}

impl DisableSubscriptionOfferUseCase {
    pub fn execute(
        repository: &mut impl SubscriptionOfferRepository,
        id: u64,
    ) -> Result<SubscriptionOfferView, ApplicationError> {
        let mut offer = repository
            .find_by_id(SubscriptionOfferId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))?;
        offer.disable();
        repository.save(offer.clone()).map_err(ApplicationError::from)?;
        Ok(SubscriptionOfferView::from(offer))
    }
}

impl DeleteSubscriptionOfferUseCase {
    pub fn execute(
        repository: &mut impl SubscriptionOfferRepository,
        id: u64,
    ) -> Result<(), ApplicationError> {
        if repository
            .delete(SubscriptionOfferId(id))
            .map_err(ApplicationError::from)?
        {
            Ok(())
        } else {
            Err(ApplicationError::not_found(
                "Offre d'abonnement introuvable.",
            ))
        }
    }
}

impl SearchSubscriptionOffersUseCase {
    pub fn execute(
        repository: &impl SubscriptionOfferRepository,
        query: SearchSubscriptionOffersQuery,
    ) -> Result<Vec<SubscriptionOfferView>, ApplicationError> {
        let status = query
            .status
            .as_deref()
            .map(SubscriptionOfferStatus::parse)
            .transpose()
            .map_err(ApplicationError::validation)?;

        Ok(repository
            .search(query.term.as_deref(), status)
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(SubscriptionOfferView::from)
            .collect())
    }
}

impl GetSubscriptionOfferDetailsUseCase {
    pub fn execute(
        repository: &impl SubscriptionOfferRepository,
        id: u64,
    ) -> Result<SubscriptionOfferView, ApplicationError> {
        repository
            .find_by_id(SubscriptionOfferId(id))
            .map_err(ApplicationError::from)?
            .map(SubscriptionOfferView::from)
            .ok_or_else(|| ApplicationError::not_found("Offre d'abonnement introuvable."))
    }
}

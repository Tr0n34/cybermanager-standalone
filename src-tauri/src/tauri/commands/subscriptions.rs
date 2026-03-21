use tauri::State;

use crate::application::usecases::subscriptions::{
    CreateSubscriptionOfferUseCase, DeleteSubscriptionOfferUseCase,
    DisableSubscriptionOfferUseCase, EnableSubscriptionOfferUseCase,
    GetSubscriptionOfferDetailsUseCase, SearchSubscriptionOffersUseCase,
    UpdateSubscriptionOfferUseCase,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::dto::subscriptions::{
    CreateSubscriptionOfferCommandDto, SearchSubscriptionOffersQueryDto, SubscriptionOfferDto,
    UpdateSubscriptionOfferCommandDto,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::mappers::subscriptions::{
    to_create_subscription_offer_command, to_search_subscription_offers_query,
    to_subscription_offer_dto, to_update_subscription_offer_command,
};
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_subscription_offers(
    state: State<'_, AppState>,
    query: SearchSubscriptionOffersQueryDto,
) -> Result<Vec<SubscriptionOfferDto>, TransportErrorDto> {
    let repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    SearchSubscriptionOffersUseCase::execute(
        &*repository,
        to_search_subscription_offers_query(query),
    )
    .map(|offers| offers.into_iter().map(to_subscription_offer_dto).collect())
    .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_subscription_offer_details(
    state: State<'_, AppState>,
    id: u64,
) -> Result<SubscriptionOfferDto, TransportErrorDto> {
    let repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    GetSubscriptionOfferDetailsUseCase::execute(&*repository, id)
        .map(to_subscription_offer_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn create_subscription_offer(
    state: State<'_, AppState>,
    command: CreateSubscriptionOfferCommandDto,
) -> Result<SubscriptionOfferDto, TransportErrorDto> {
    let mut repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    CreateSubscriptionOfferUseCase::execute(
        &mut *repository,
        to_create_subscription_offer_command(command),
    )
    .map(to_subscription_offer_dto)
    .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_subscription_offer(
    state: State<'_, AppState>,
    command: UpdateSubscriptionOfferCommandDto,
) -> Result<SubscriptionOfferDto, TransportErrorDto> {
    let mut repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    UpdateSubscriptionOfferUseCase::execute(
        &mut *repository,
        to_update_subscription_offer_command(command),
    )
    .map(to_subscription_offer_dto)
    .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn enable_subscription_offer(
    state: State<'_, AppState>,
    id: u64,
) -> Result<SubscriptionOfferDto, TransportErrorDto> {
    let mut repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    EnableSubscriptionOfferUseCase::execute(&mut *repository, id)
        .map(to_subscription_offer_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn disable_subscription_offer(
    state: State<'_, AppState>,
    id: u64,
) -> Result<SubscriptionOfferDto, TransportErrorDto> {
    let mut repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    DisableSubscriptionOfferUseCase::execute(&mut *repository, id)
        .map(to_subscription_offer_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn delete_subscription_offer(
    state: State<'_, AppState>,
    id: u64,
) -> Result<(), TransportErrorDto> {
    let mut repository = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    DeleteSubscriptionOfferUseCase::execute(&mut *repository, id).map_err(to_transport_error_dto)
}

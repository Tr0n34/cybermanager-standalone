use crate::application::commands::subscriptions::{
    CreateSubscriptionOfferCommand, UpdateSubscriptionOfferCommand,
};
use crate::application::queries::subscriptions::SearchSubscriptionOffersQuery;
use crate::application::views::subscriptions::SubscriptionOfferView;
use crate::tauri::dto::subscriptions::{
    CreateSubscriptionOfferCommandDto, SearchSubscriptionOffersQueryDto, SubscriptionOfferDto,
    UpdateSubscriptionOfferCommandDto,
};

pub fn to_create_subscription_offer_command(
    dto: CreateSubscriptionOfferCommandDto,
) -> CreateSubscriptionOfferCommand {
    CreateSubscriptionOfferCommand {
        name: dto.name,
        price_cents: dto.price_cents,
        included_minutes: dto.included_minutes,
        vat_rate_percent: dto.vat_rate_percent,
    }
}

pub fn to_update_subscription_offer_command(
    dto: UpdateSubscriptionOfferCommandDto,
) -> UpdateSubscriptionOfferCommand {
    UpdateSubscriptionOfferCommand {
        id: dto.id,
        name: dto.name,
        price_cents: dto.price_cents,
        included_minutes: dto.included_minutes,
        vat_rate_percent: dto.vat_rate_percent,
    }
}

pub fn to_search_subscription_offers_query(
    dto: SearchSubscriptionOffersQueryDto,
) -> SearchSubscriptionOffersQuery {
    SearchSubscriptionOffersQuery {
        term: dto.term,
        status: dto.status,
    }
}

pub fn to_subscription_offer_dto(view: SubscriptionOfferView) -> SubscriptionOfferDto {
    SubscriptionOfferDto {
        id: view.id,
        name: view.name,
        price_cents: view.price_cents,
        included_minutes: view.included_minutes,
        vat_rate_percent: view.vat_rate_percent,
        status: view.status,
    }
}

use crate::application::commands::customers::{CreateCustomerCommand, UpdateCustomerCommand};
use crate::application::queries::customers::SearchCustomersQuery;
use crate::application::views::customers::{
    CustomerDebtView, CustomerDetailsView, CustomerPurchaseView, CustomerSessionCommentView,
    CustomerSummaryView,
};
use crate::tauri::dto::customers::{
    CreateCustomerCommandDto, CustomerDebtDto, CustomerDetailsDto, CustomerPurchaseDto,
    CustomerSessionCommentDto, CustomerSummaryDto, SearchCustomersQueryDto, UpdateCustomerCommandDto,
};

pub fn to_create_customer_command(dto: CreateCustomerCommandDto) -> CreateCustomerCommand {
    CreateCustomerCommand {
        full_name: dto.full_name,
        email: dto.email,
        phone: dto.phone,
        customer_type: dto.customer_type,
        subscription_offer_id: dto.subscription_offer_id,
    }
}

pub fn to_update_customer_command(dto: UpdateCustomerCommandDto) -> UpdateCustomerCommand {
    UpdateCustomerCommand {
        id: dto.id,
        full_name: dto.full_name,
        email: dto.email,
        phone: dto.phone,
        customer_type: dto.customer_type,
        subscription_offer_id: dto.subscription_offer_id,
    }
}

pub fn to_search_customers_query(dto: SearchCustomersQueryDto) -> SearchCustomersQuery {
    SearchCustomersQuery {
        term: dto.term,
        customer_type: dto.customer_type,
    }
}

pub fn to_customer_summary_dto(view: CustomerSummaryView) -> CustomerSummaryDto {
        CustomerSummaryDto {
            id: view.id,
            full_name: view.full_name,
            email: view.email,
            phone: view.phone,
            customer_type: view.customer_type,
        status: view.status,
        current_subscription_name: view.current_subscription_name,
        remaining_minutes: view.remaining_minutes,
        open_debt_cents: view.open_debt_cents,
    }
}

pub fn to_customer_details_dto(view: CustomerDetailsView) -> CustomerDetailsDto {
        CustomerDetailsDto {
            id: view.id,
            full_name: view.full_name,
            email: view.email,
            phone: view.phone,
            customer_type: view.customer_type,
        status: view.status,
        current_subscription_name: view.current_subscription_name,
        remaining_minutes: view.remaining_minutes,
        open_debt_cents: view.open_debt_cents,
        purchase_history: view
            .purchase_history
            .into_iter()
            .map(to_purchase_dto)
            .collect(),
        open_debts: view.open_debts.into_iter().map(to_debt_dto).collect(),
        session_comments: view
            .session_comments
            .into_iter()
            .map(to_session_comment_dto)
            .collect(),
    }
}

fn to_purchase_dto(view: CustomerPurchaseView) -> CustomerPurchaseDto {
    CustomerPurchaseDto {
        label: view.label,
        amount_cents: view.amount_cents,
        occurred_at: view.occurred_at,
    }
}

fn to_debt_dto(view: CustomerDebtView) -> CustomerDebtDto {
    CustomerDebtDto {
        label: view.label,
        amount_cents: view.amount_cents,
        occurred_at: view.occurred_at,
    }
}

fn to_session_comment_dto(view: CustomerSessionCommentView) -> CustomerSessionCommentDto {
    CustomerSessionCommentDto {
        occurred_at: view.occurred_at,
        comment: view.comment,
    }
}

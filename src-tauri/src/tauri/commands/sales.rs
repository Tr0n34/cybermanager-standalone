use tauri::State;

use crate::application::usecases::sales::{
    CreateSaleUseCase, DeleteSaleUseCase, GetPricingRulesUseCase, MergeSaleLinesUseCase,
    ReplacePricingRulesUseCase, SearchOpenDebtsUseCase, SearchSalesUseCase, SettleDebtUseCase,
    ToggleSaleDebtUseCase,
};
use crate::tauri::dto::sales::{
    CreateSaleCommandDto, DebtDto, DeleteSaleCommandDto, MergeSaleLinesCommandDto, PricingRuleDto,
    ReplacePricingCommandDto, SaleDto, SearchDebtsQueryDto, SearchSalesQueryDto,
    ToggleSaleDebtCommandDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::sales::{
    to_create_sale_command, to_debt_dto, to_delete_sale_command, to_merge_sale_lines_command,
    to_pricing_rule_dto, to_replace_pricing_command, to_sale_dto, to_search_debts_query,
    to_search_sales_query, to_toggle_sale_debt_command,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_sales_of_day(
    state: State<'_, AppState>,
    query: SearchSalesQueryDto,
) -> Result<Vec<SaleDto>, TransportErrorDto> {
    let repository = state.sales_repository().map_err(to_transport_error_dto)?;
    Ok(
        SearchSalesUseCase::execute(&*repository, to_search_sales_query(query))
            .map_err(to_transport_error_dto)?
            .into_iter()
            .map(to_sale_dto)
            .collect(),
    )
}

#[::tauri::command]
pub fn create_sale(
    state: State<'_, AppState>,
    command: CreateSaleCommandDto,
) -> Result<SaleDto, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let mut sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    CreateSaleUseCase::execute(
        &mut *repository,
        &mut *customers,
        &mut *sessions,
        &*subscriptions,
        to_create_sale_command(command),
    )
        .map(to_sale_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_connection_pricing(
    state: State<'_, AppState>,
) -> Result<Vec<PricingRuleDto>, TransportErrorDto> {
    let repository = state.sales_repository().map_err(to_transport_error_dto)?;
    Ok(
        GetPricingRulesUseCase::execute(&*repository)
            .map_err(to_transport_error_dto)?
            .into_iter()
            .map(to_pricing_rule_dto)
            .collect(),
    )
}

#[::tauri::command]
pub fn replace_connection_pricing(
    state: State<'_, AppState>,
    command: ReplacePricingCommandDto,
) -> Result<Vec<PricingRuleDto>, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    ReplacePricingRulesUseCase::execute(&mut *repository, to_replace_pricing_command(command))
        .map(|rules| rules.into_iter().map(to_pricing_rule_dto).collect())
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn search_open_debts(
    state: State<'_, AppState>,
    query: SearchDebtsQueryDto,
) -> Result<Vec<DebtDto>, TransportErrorDto> {
    let repository = state.sales_repository().map_err(to_transport_error_dto)?;
    Ok(
        SearchOpenDebtsUseCase::execute(&*repository, to_search_debts_query(query))
            .map_err(to_transport_error_dto)?
            .into_iter()
            .map(to_debt_dto)
            .collect(),
    )
}

#[::tauri::command]
pub fn settle_debt(
    state: State<'_, AppState>,
    debt_id: u64,
) -> Result<DebtDto, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let mut sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    SettleDebtUseCase::execute(&mut *repository, &mut *customers, &mut *sessions, &*subscriptions, debt_id)
        .map(to_debt_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn toggle_sale_debt(
    state: State<'_, AppState>,
    command: ToggleSaleDebtCommandDto,
) -> Result<SaleDto, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let mut sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    ToggleSaleDebtUseCase::execute(
        &mut *repository,
        &mut *customers,
        &mut *sessions,
        &*subscriptions,
        to_toggle_sale_debt_command(command),
    )
        .map(to_sale_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn delete_sale(
    state: State<'_, AppState>,
    command: DeleteSaleCommandDto,
) -> Result<SaleDto, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    let mut customers = state.customers_repository().map_err(to_transport_error_dto)?;
    let mut sessions = state.sessions_repository().map_err(to_transport_error_dto)?;
    let subscriptions = state.subscriptions_repository().map_err(to_transport_error_dto)?;
    DeleteSaleUseCase::execute(
        &mut *repository,
        &mut *customers,
        &mut *sessions,
        &*subscriptions,
        to_delete_sale_command(command),
    )
        .map(to_sale_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn merge_sale_lines(
    state: State<'_, AppState>,
    command: MergeSaleLinesCommandDto,
) -> Result<SaleDto, TransportErrorDto> {
    let mut repository = state.sales_repository().map_err(to_transport_error_dto)?;
    MergeSaleLinesUseCase::execute(&mut *repository, to_merge_sale_lines_command(command))
        .map(to_sale_dto)
        .map_err(to_transport_error_dto)
}

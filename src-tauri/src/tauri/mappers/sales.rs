use crate::application::commands::sales::{
    CreateSaleCommand, DeleteSaleCommand, MergeSaleLinesCommand, PricingRuleInput,
    ReplacePricingCommand, ToggleSaleDebtCommand,
};
use crate::application::queries::sales::{SearchDebtsQuery, SearchSalesQuery};
use crate::application::views::sales::{DebtView, PricingRuleView, SaleView};
use crate::tauri::dto::sales::{
    CreateSaleCommandDto, DebtDto, DeleteSaleCommandDto, MergeSaleLinesCommandDto, PricingRuleDto,
    ReplacePricingCommandDto, SaleDto, SearchDebtsQueryDto, SearchSalesQueryDto,
    ToggleSaleDebtCommandDto,
};

pub fn to_search_sales_query(dto: SearchSalesQueryDto) -> SearchSalesQuery {
    SearchSalesQuery { date: dto.date, term: dto.term, sale_type: dto.sale_type }
}

pub fn to_search_debts_query(dto: SearchDebtsQueryDto) -> SearchDebtsQuery {
    SearchDebtsQuery { term: dto.term }
}

pub fn to_create_sale_command(dto: CreateSaleCommandDto) -> CreateSaleCommand {
    CreateSaleCommand {
        session_id: dto.session_id,
        customer_name: dto.customer_name,
        sale_type: dto.sale_type,
        label: dto.label,
        quantity: dto.quantity,
        amount_cents: dto.amount_cents,
        create_debt: dto.create_debt,
    }
}

pub fn to_toggle_sale_debt_command(dto: ToggleSaleDebtCommandDto) -> ToggleSaleDebtCommand {
    ToggleSaleDebtCommand {
        sale_id: dto.sale_id,
        create_debt: dto.create_debt,
    }
}

pub fn to_delete_sale_command(dto: DeleteSaleCommandDto) -> DeleteSaleCommand {
    DeleteSaleCommand { sale_id: dto.sale_id }
}

pub fn to_merge_sale_lines_command(dto: MergeSaleLinesCommandDto) -> MergeSaleLinesCommand {
    MergeSaleLinesCommand {
        source_sale_id: dto.source_sale_id,
        target_sale_id: dto.target_sale_id,
    }
}

pub fn to_replace_pricing_command(dto: ReplacePricingCommandDto) -> ReplacePricingCommand {
    ReplacePricingCommand {
        rules: dto.rules.into_iter().map(|rule| PricingRuleInput {
            id: rule.id,
            hours: rule.hours,
            minutes: rule.minutes,
            duration_minutes: rule.duration_minutes,
            price_cents: rule.price_cents,
            vat_rate_percent: rule.vat_rate_percent,
        }).collect(),
    }
}

pub fn to_pricing_rule_dto(view: PricingRuleView) -> PricingRuleDto {
    PricingRuleDto {
        id: view.id,
        hours: view.hours,
        minutes: view.minutes,
        duration_minutes: view.duration_minutes,
        price_cents: view.price_cents,
        vat_rate_percent: view.vat_rate_percent,
    }
}

pub fn to_sale_dto(view: SaleView) -> SaleDto {
    SaleDto {
        id: view.id,
        session_id: view.session_id,
        customer_name: view.customer_name,
        sale_type: view.sale_type,
        label: view.label,
        quantity: view.quantity,
        amount_cents: view.amount_cents,
        created_at: view.created_at,
        debt_created: view.debt_created,
    }
}

pub fn to_debt_dto(view: DebtView) -> DebtDto {
    DebtDto {
        id: view.id,
        sale_id: view.sale_id,
        session_id: view.session_id,
        customer_name: view.customer_name,
        label: view.label,
        amount_cents: view.amount_cents,
        created_at: view.created_at,
        status: view.status,
    }
}

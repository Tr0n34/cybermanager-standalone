use crate::application::commands::sales::{
    CreateSaleCommand, DeleteSaleCommand, MergeSaleLinesCommand, ReplacePricingCommand,
    ToggleSaleDebtCommand,
};
use crate::application::error::ApplicationError;
use crate::application::queries::sales::{SearchDebtsQuery, SearchSalesQuery};
use crate::application::views::sales::{DebtView, PricingRuleView, SaleView};
use crate::domain::model::sales::{
    calculate_connection_price_cents, DebtRecord, PricingRule, SaleRecord,
};
use crate::domain::model::customers::{Customer, CustomerType};
use crate::domain::port::customers::CustomerRepository;
use crate::domain::port::sessions::SessionRepository;
use crate::domain::port::sales::SalesRepository;
use crate::domain::port::subscriptions::SubscriptionOfferRepository;
use chrono::Local;

pub struct SearchSalesUseCase;
pub struct CreateSaleUseCase;
pub struct GetPricingRulesUseCase;
pub struct ReplacePricingRulesUseCase;
pub struct SearchOpenDebtsUseCase;
pub struct SettleDebtUseCase;
pub struct ToggleSaleDebtUseCase;
pub struct DeleteSaleUseCase;
pub struct MergeSaleLinesUseCase;

impl SearchSalesUseCase {
    pub fn execute(
        repository: &impl SalesRepository,
        query: SearchSalesQuery,
    ) -> Result<Vec<SaleView>, ApplicationError> {
        Ok(repository
            .sales_of_day(
                query.date.as_deref(),
                query.term.as_deref(),
                query.sale_type.as_deref(),
            )
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(SaleView::from)
            .collect())
    }
}

impl CreateSaleUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        customers: &mut impl CustomerRepository,
        sessions: &mut impl SessionRepository,
        subscriptions: &impl SubscriptionOfferRepository,
        command: CreateSaleCommand,
    ) -> Result<SaleView, ApplicationError> {
        if command.customer_name.trim().is_empty() {
            return Err(ApplicationError::validation("Le client est requis."));
        }
        if command.quantity == 0 {
            return Err(ApplicationError::validation("La quantite doit etre strictement positive."));
        }
        let sale = SaleRecord {
            id: repository.next_sale_id().map_err(ApplicationError::from)?,
            session_id: command.session_id,
            customer_name: command.customer_name.trim().to_string(),
            sale_type: command.sale_type.trim().to_uppercase(),
            label: command.label.trim().to_string(),
            quantity: command.quantity,
            amount_cents: command.amount_cents,
            created_at: current_iso_date(),
            debt_created: command.create_debt,
        };
        let created = repository.add_sale(sale).map_err(ApplicationError::from)?;
        sync_subscription_credit(repository, customers, sessions, subscriptions, &created, 1)?;

        if command.create_debt {
            let debt_id = repository.next_debt_id().map_err(ApplicationError::from)?;
            repository
                .add_debt(DebtRecord {
                id: debt_id,
                sale_id: Some(created.id),
                session_id: created.session_id,
                customer_name: created.customer_name.clone(),
                label: created.label.clone(),
                amount_cents: created.amount_cents,
                created_at: current_display_datetime(),
                status: "OPEN".to_string(),
                })
                .map_err(ApplicationError::from)?;
        }

        Ok(SaleView::from(created))
    }
}

impl GetPricingRulesUseCase {
    pub fn execute(repository: &impl SalesRepository) -> Result<Vec<PricingRuleView>, ApplicationError> {
        Ok(repository
            .pricing_rules()
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(PricingRuleView::from)
            .collect())
    }
}

impl ReplacePricingRulesUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        command: ReplacePricingCommand,
    ) -> Result<Vec<PricingRuleView>, ApplicationError> {
        if command.rules.is_empty() {
            return Err(ApplicationError::validation("La grille tarifaire est vide."));
        }
        let rules = command
            .rules
            .into_iter()
            .map(|rule| PricingRule {
                id: rule.id,
                hours: rule.hours,
                minutes: rule.minutes,
                duration_minutes: rule.duration_minutes,
                price_cents: rule.price_cents,
                vat_rate_percent: rule.vat_rate_percent,
            })
            .collect::<Vec<_>>();
        Ok(repository
            .replace_pricing_rules(rules)
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(PricingRuleView::from)
            .collect())
    }
}

impl SearchOpenDebtsUseCase {
    pub fn execute(
        repository: &impl SalesRepository,
        query: SearchDebtsQuery,
    ) -> Result<Vec<DebtView>, ApplicationError> {
        Ok(repository
            .open_debts(query.term.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(DebtView::from)
            .collect())
    }
}

impl SettleDebtUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        _customers: &mut impl CustomerRepository,
        _sessions: &mut impl SessionRepository,
        _subscriptions: &impl SubscriptionOfferRepository,
        debt_id: u64,
    ) -> Result<DebtView, ApplicationError> {
        let settled = repository
            .settle_debt(debt_id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Dette introuvable."))?;
        Ok(DebtView::from(settled))
    }
}

impl ToggleSaleDebtUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        _customers: &mut impl CustomerRepository,
        _sessions: &mut impl SessionRepository,
        _subscriptions: &impl SubscriptionOfferRepository,
        command: ToggleSaleDebtCommand,
    ) -> Result<SaleView, ApplicationError> {
        let updated = repository
            .update_sale_debt_state(command.sale_id, command.create_debt)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Vente introuvable."))?;

        if command.create_debt {
            repository
                .remove_open_debt_for_sale(updated.id)
                .map_err(ApplicationError::from)?;
            let debt_id = repository.next_debt_id().map_err(ApplicationError::from)?;
            repository
                .add_debt(DebtRecord {
                id: debt_id,
                sale_id: Some(updated.id),
                session_id: updated.session_id,
                customer_name: updated.customer_name.clone(),
                label: updated.label.clone(),
                amount_cents: updated.amount_cents,
                created_at: current_display_datetime(),
                status: "OPEN".to_string(),
                })
                .map_err(ApplicationError::from)?;
        } else {
            repository
                .remove_open_debt_for_sale(updated.id)
                .map_err(ApplicationError::from)?;
        }

        Ok(SaleView::from(updated))
    }
}

fn current_iso_date() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn current_display_datetime() -> String {
    Local::now().format("%d/%m/%Y %H:%M").to_string()
}

impl DeleteSaleUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        customers: &mut impl CustomerRepository,
        sessions: &mut impl SessionRepository,
        subscriptions: &impl SubscriptionOfferRepository,
        command: DeleteSaleCommand,
    ) -> Result<SaleView, ApplicationError> {
        repository
            .remove_open_debt_for_sale(command.sale_id)
            .map_err(ApplicationError::from)?;
        let deleted = repository
            .delete_sale(command.sale_id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Ligne introuvable."))?;
        sync_subscription_credit(
            repository,
            customers,
            sessions,
            subscriptions,
            &deleted,
            -1,
        )?;
        Ok(SaleView::from(deleted))
    }
}

impl MergeSaleLinesUseCase {
    pub fn execute(
        repository: &mut impl SalesRepository,
        command: MergeSaleLinesCommand,
    ) -> Result<SaleView, ApplicationError> {
        if command.source_sale_id == command.target_sale_id {
            return Err(ApplicationError::validation("Deux lignes distinctes sont requises pour la fusion."));
        }

        let source = repository
            .find_sale_by_id(command.source_sale_id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Ligne source introuvable."))?;
        let target = repository
            .find_sale_by_id(command.target_sale_id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Ligne cible introuvable."))?;

        validate_mergeable_product_lines(&source, &target)?;

        repository
            .remove_open_debt_for_sale(source.id)
            .map_err(ApplicationError::from)?;
        repository
            .remove_open_debt_for_sale(target.id)
            .map_err(ApplicationError::from)?;
        repository
            .delete_sale(source.id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Ligne source introuvable."))?;
        repository
            .delete_sale(target.id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Ligne cible introuvable."))?;

        let merged = SaleRecord {
            id: repository.next_sale_id().map_err(ApplicationError::from)?,
            session_id: target.session_id,
            customer_name: target.customer_name.clone(),
            sale_type: target.sale_type.clone(),
            label: target.label.clone(),
            quantity: source.quantity + target.quantity,
            amount_cents: source.amount_cents + target.amount_cents,
            created_at: target.created_at.clone(),
            debt_created: target.debt_created,
        };
        let created = repository.add_sale(merged).map_err(ApplicationError::from)?;

        if created.debt_created {
            let debt_id = repository.next_debt_id().map_err(ApplicationError::from)?;
            repository
                .add_debt(DebtRecord {
                    id: debt_id,
                    sale_id: Some(created.id),
                    session_id: created.session_id,
                    customer_name: created.customer_name.clone(),
                    label: created.label.clone(),
                    amount_cents: created.amount_cents,
                    created_at: current_display_datetime(),
                    status: "OPEN".to_string(),
                })
                .map_err(ApplicationError::from)?;
        }

        Ok(SaleView::from(created))
    }
}

fn sync_subscription_credit(
    repository: &impl SalesRepository,
    customers: &mut impl CustomerRepository,
    sessions: &mut impl SessionRepository,
    subscriptions: &impl SubscriptionOfferRepository,
    sale: &SaleRecord,
    direction: i32,
) -> Result<(), ApplicationError> {
    if direction == 0 || sale.sale_type != "SUBSCRIPTION" {
        return Ok(());
    }

    let Some(offer) = subscriptions
        .find_by_name(&sale.label)
        .map_err(ApplicationError::from)?
    else {
        return Ok(());
    };
    let delta_minutes = i32::try_from(offer.included_minutes()).unwrap_or(i32::MAX) * direction;
    let offer_name = offer.name().to_string();

    if let Some(mut customer) = customers
        .find_by_name(&sale.customer_name)
        .map_err(ApplicationError::from)?
    {
        if delta_minutes >= 0 {
            customer.apply_subscription_offer(offer_name.clone(), delta_minutes);
        } else {
            customer.consume_minutes(-delta_minutes);
        }
        customers.save(customer).map_err(ApplicationError::from)?;
    } else if delta_minutes > 0 {
        let mut customer = Customer::create(
            customers.next_id().map_err(ApplicationError::from)?,
            sale.customer_name.clone(),
            None,
            None,
            CustomerType::Subscriber,
            Some(offer_name),
            0,
        )
        .map_err(ApplicationError::validation)?;
        customer.add_minutes(delta_minutes);
        customers.save(customer).map_err(ApplicationError::from)?;
    }

    let target_session_id = sale.session_id.or_else(|| {
        sessions
            .current_sessions(None)
            .ok()
            .into_iter()
            .flatten()
            .find(|session| session.customer_name.eq_ignore_ascii_case(&sale.customer_name))
            .map(|session| session.id)
    });

    if let Some(session_id) = target_session_id
        && let Some(mut session) = sessions.find_by_id(session_id).map_err(ApplicationError::from)?
    {
        session.credit_minutes = (session.credit_minutes + delta_minutes).max(0);
        session.amount_due_cents = recompute_connection_amount_due(&session, repository)?;
        sessions.save(session).map_err(ApplicationError::from)?;
    }

    Ok(())
}

fn validate_mergeable_product_lines(source: &SaleRecord, target: &SaleRecord) -> Result<(), ApplicationError> {
    let is_mergeable_kind = |sale: &SaleRecord| sale.sale_type == "PRODUCT";
    if !is_mergeable_kind(source) || !is_mergeable_kind(target) {
        return Err(ApplicationError::validation(
            "Seules deux lignes produit identiques peuvent etre fusionnees.",
        ));
    }

    let same_identity = source.customer_name.eq_ignore_ascii_case(&target.customer_name)
        && source.session_id == target.session_id
        && source.created_at == target.created_at
        && source.label.eq_ignore_ascii_case(&target.label)
        && source.amount_cents.saturating_mul(target.quantity as u64)
            == target.amount_cents.saturating_mul(source.quantity as u64)
        && source.debt_created == target.debt_created;

    if !same_identity {
        return Err(ApplicationError::validation(
            "Les lignes doivent etre strictement identiques pour etre fusionnees.",
        ));
    }

    Ok(())
}

fn recompute_connection_amount_due(
    session: &crate::domain::model::sessions::SessionRecord,
    repository: &impl SalesRepository,
) -> Result<u64, ApplicationError> {
    let consumed_minutes = ((session.consumed_seconds as f64) / 60.0).ceil() as i32;
    let overflow_minutes = (consumed_minutes - session.credit_minutes.max(0)).max(0);
    if overflow_minutes == 0 {
        return Ok(0);
    }

    let pricing_rules = repository.pricing_rules().map_err(ApplicationError::from)?;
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

use crate::application::commands::invoices::{CreateManualInvoiceCommand, CreateManualInvoiceLineCommand};
use crate::application::error::ApplicationError;
use crate::application::queries::invoices::SearchInvoicesQuery;
use crate::application::views::invoices::{InvoiceDetailView, InvoiceSummaryPageView, InvoiceSummaryView};
use crate::domain::model::invoices::{Invoice, InvoiceIssuer, InvoiceLine, InvoiceRecipient};
use crate::domain::port::invoices::InvoiceRepository;
use chrono::Local;

pub struct SearchInvoicesUseCase;
pub struct GetInvoiceDetailUseCase;
pub struct CreateManualInvoiceUseCase;
pub struct CancelInvoiceUseCase;
pub struct ReissueInvoicePdfUseCase;
pub struct DeleteInvoiceUseCase;

impl SearchInvoicesUseCase {
    pub fn execute(
        repository: &impl InvoiceRepository,
        query: SearchInvoicesQuery,
    ) -> Result<InvoiceSummaryPageView, ApplicationError> {
        let page = query.page.max(1);
        let page_size = query.page_size.clamp(1, 100);
        let result = repository
            .search(
                query.number.as_deref(),
                query.customer.as_deref(),
                query.status.as_deref(),
                query.start_date.as_deref(),
                query.end_date.as_deref(),
                page,
                page_size,
            )
            .map_err(ApplicationError::from)?;

        Ok(InvoiceSummaryPageView::new(
            result.items.into_iter().map(InvoiceSummaryView::from).collect(),
            result.total,
            page,
            page_size,
        ))
    }
}

impl GetInvoiceDetailUseCase {
    pub fn execute(
        repository: &impl InvoiceRepository,
        id: u64,
    ) -> Result<InvoiceDetailView, ApplicationError> {
        repository
            .find_by_id(id)
            .map_err(ApplicationError::from)?
            .map(InvoiceDetailView::from)
            .ok_or_else(|| ApplicationError::not_found("Facture introuvable."))
    }
}

impl CreateManualInvoiceUseCase {
    pub fn execute(
        repository: &mut impl InvoiceRepository,
        command: CreateManualInvoiceCommand,
    ) -> Result<InvoiceDetailView, ApplicationError> {
        if command.customer_name.trim().is_empty() {
            return Err(ApplicationError::validation("Le client est requis."));
        }
        if command.issuer_legal_name.trim().is_empty() {
            return Err(ApplicationError::validation("L'emetteur est requis."));
        }
        if command.recipient_name.trim().is_empty() {
            return Err(ApplicationError::validation("Le destinataire est requis."));
        }
        if command.lines.is_empty() {
            return Err(ApplicationError::validation("Ajoutez au moins une ligne de facture."));
        }
        let id = repository.next_id().map_err(ApplicationError::from)?;
        let now = Local::now();
        let lines = command
            .lines
            .into_iter()
            .map(to_invoice_line)
            .collect::<Result<Vec<_>, ApplicationError>>()?;
        let total_ht_cents = lines
            .iter()
            .map(|line| line.unit_price_ht_cents.saturating_mul(u64::from(line.quantity)))
            .sum();
        let total_vat_cents = lines.iter().map(|line| line.vat_cents).sum();
        let total_cents = total_ht_cents + total_vat_cents;
        let invoice = Invoice {
            id,
            number: format!("FAC-{}-{:04}", now.format("%Y"), id),
            customer_name: command.customer_name.trim().to_string(),
            status: "ISSUED".to_string(),
            issued_at: now.format("%d/%m/%Y %H:%M").to_string(),
            issuer: InvoiceIssuer {
                legal_name: command.issuer_legal_name.trim().to_string(),
                registration_number: command.issuer_registration_number.trim().to_string(),
                tax_identifier: command.issuer_tax_identifier.trim().to_string(),
                address: command.issuer_address.trim().to_string(),
                phone: command.issuer_phone.trim().to_string(),
                email: command.issuer_email.trim().to_string(),
            },
            recipient: InvoiceRecipient {
                name: command.recipient_name.trim().to_string(),
                email: command.recipient_email.trim().to_string(),
                address: command.recipient_address.trim().to_string(),
            },
            total_ht_cents,
            total_vat_cents,
            total_cents,
            lines,
            pdf_status: "GENERATED".to_string(),
        };
        Ok(InvoiceDetailView::from(
            repository.save(invoice).map_err(ApplicationError::from)?,
        ))
    }
}

impl CancelInvoiceUseCase {
    pub fn execute(
        repository: &mut impl InvoiceRepository,
        id: u64,
    ) -> Result<InvoiceDetailView, ApplicationError> {
        let mut invoice = repository
            .find_by_id(id)
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Facture introuvable."))?;
        invoice.status = "CANCELLED".to_string();
        Ok(InvoiceDetailView::from(
            repository.save(invoice).map_err(ApplicationError::from)?,
        ))
    }
}

impl ReissueInvoicePdfUseCase {
    pub fn execute(
        repository: &impl InvoiceRepository,
        id: u64,
    ) -> Result<InvoiceDetailView, ApplicationError> {
        repository
            .find_by_id(id)
            .map_err(ApplicationError::from)?
            .map(InvoiceDetailView::from)
            .ok_or_else(|| ApplicationError::not_found("Facture introuvable."))
    }
}

impl DeleteInvoiceUseCase {
    pub fn execute(repository: &mut impl InvoiceRepository, id: u64) -> Result<(), ApplicationError> {
        let existing = repository.find_by_id(id).map_err(ApplicationError::from)?;
        if existing.is_none() {
            return Err(ApplicationError::not_found("Facture introuvable."));
        }

        repository.delete(id).map_err(ApplicationError::from)
    }
}

fn to_invoice_line(command: CreateManualInvoiceLineCommand) -> Result<InvoiceLine, ApplicationError> {
    let label = command.label.trim().to_string();
    if label.is_empty() {
        return Err(ApplicationError::validation("Chaque ligne de facture doit avoir un libelle."));
    }
    if command.quantity == 0 {
        return Err(ApplicationError::validation("Chaque ligne de facture doit avoir une quantite strictement positive."));
    }
    if command.unit_price_ht_cents == 0 {
        return Err(ApplicationError::validation("Chaque ligne de facture doit avoir un montant HT strictement positif."));
    }
    if !command.vat_rate_percent.is_finite() || !(0.0..=100.0).contains(&command.vat_rate_percent) {
        return Err(ApplicationError::validation("La TVA de chaque ligne doit etre comprise entre 0 et 100%."));
    }
    let total_ht_cents = command
        .unit_price_ht_cents
        .saturating_mul(u64::from(command.quantity));
    let vat_cents = ((total_ht_cents as f64) * command.vat_rate_percent / 100.0).round() as u64;

    Ok(InvoiceLine {
        label,
        quantity: command.quantity,
        unit_price_ht_cents: command.unit_price_ht_cents,
        vat_rate_percent: command.vat_rate_percent,
        vat_cents,
    })
}

use crate::application::commands::invoices::{
    CreateManualInvoiceCommand, CreateManualInvoiceLineCommand,
};
use crate::application::queries::invoices::SearchInvoicesQuery;
use crate::application::views::invoices::{
    InvoiceDetailView, InvoiceIssuerView, InvoiceLineView, InvoiceRecipientView, InvoiceSummaryPageView,
    InvoiceSummaryView,
};
use crate::tauri::dto::invoices::{
    CreateManualInvoiceCommandDto, CreateManualInvoiceLineDto, InvoiceDetailDto, InvoiceIssuerDto,
    InvoiceLineDto, InvoiceRecipientDto, InvoiceSummaryDto, InvoiceSummaryPageDto, SearchInvoicesQueryDto,
};

pub fn to_search_invoices_query(dto: SearchInvoicesQueryDto) -> SearchInvoicesQuery {
    SearchInvoicesQuery {
        number: dto.number,
        customer: dto.customer,
        status: dto.status,
        start_date: dto.start_date,
        end_date: dto.end_date,
        page: dto.page.unwrap_or(1),
        page_size: dto.page_size.unwrap_or(10),
    }
}

pub fn to_create_manual_invoice_command(dto: CreateManualInvoiceCommandDto) -> CreateManualInvoiceCommand {
    CreateManualInvoiceCommand {
        customer_name: dto.customer_name,
        issuer_legal_name: dto.issuer_legal_name,
        issuer_registration_number: dto.issuer_registration_number,
        issuer_tax_identifier: dto.issuer_tax_identifier,
        issuer_address: dto.issuer_address,
        issuer_phone: dto.issuer_phone,
        issuer_email: dto.issuer_email,
        recipient_name: dto.recipient_name,
        recipient_email: dto.recipient_email,
        recipient_address: dto.recipient_address,
        lines: dto.lines.into_iter().map(to_create_manual_invoice_line_command).collect(),
    }
}

fn to_create_manual_invoice_line_command(dto: CreateManualInvoiceLineDto) -> CreateManualInvoiceLineCommand {
    CreateManualInvoiceLineCommand {
        label: dto.label,
        quantity: dto.quantity,
        unit_price_ht_cents: dto.unit_price_ht_cents,
        vat_rate_percent: dto.vat_rate_percent,
    }
}

pub fn to_invoice_summary_dto(view: InvoiceSummaryView) -> InvoiceSummaryDto {
    InvoiceSummaryDto {
        id: view.id,
        number: view.number,
        customer_name: view.customer_name,
        status: view.status,
        issued_at: view.issued_at,
        total_cents: view.total_cents,
        pdf_status: view.pdf_status,
    }
}

pub fn to_invoice_summary_page_dto(view: InvoiceSummaryPageView) -> InvoiceSummaryPageDto {
    InvoiceSummaryPageDto {
        items: view.items.into_iter().map(to_invoice_summary_dto).collect(),
        total: view.total,
        page: view.page,
        page_size: view.page_size,
    }
}

fn to_invoice_line_dto(view: InvoiceLineView) -> InvoiceLineDto {
    InvoiceLineDto {
        label: view.label,
        quantity: view.quantity,
        unit_price_ht_cents: view.unit_price_ht_cents,
        vat_rate_percent: view.vat_rate_percent,
        vat_cents: view.vat_cents,
        total_ht_cents: view.total_ht_cents,
        total_cents: view.total_cents,
    }
}

fn to_invoice_issuer_dto(view: InvoiceIssuerView) -> InvoiceIssuerDto {
    InvoiceIssuerDto {
        legal_name: view.legal_name,
        registration_number: view.registration_number,
        tax_identifier: view.tax_identifier,
        address: view.address,
        phone: view.phone,
        email: view.email,
    }
}

fn to_invoice_recipient_dto(view: InvoiceRecipientView) -> InvoiceRecipientDto {
    InvoiceRecipientDto {
        name: view.name,
        email: view.email,
        address: view.address,
    }
}

pub fn to_invoice_detail_dto(view: InvoiceDetailView) -> InvoiceDetailDto {
    InvoiceDetailDto {
        id: view.id,
        number: view.number,
        customer_name: view.customer_name,
        status: view.status,
        issued_at: view.issued_at,
        issuer: to_invoice_issuer_dto(view.issuer),
        recipient: to_invoice_recipient_dto(view.recipient),
        total_ht_cents: view.total_ht_cents,
        total_vat_cents: view.total_vat_cents,
        total_cents: view.total_cents,
        pdf_status: view.pdf_status,
        lines: view.lines.into_iter().map(to_invoice_line_dto).collect(),
    }
}

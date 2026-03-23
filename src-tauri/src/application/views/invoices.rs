use crate::domain::model::invoices::{Invoice, InvoiceIssuer, InvoiceLine, InvoiceRecipient};

#[derive(Clone, Debug)]
pub struct InvoiceIssuerView {
    pub legal_name: String,
    pub registration_number: String,
    pub tax_identifier: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceRecipientView {
    pub name: String,
    pub email: String,
    pub address: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceLineView {
    pub label: String,
    pub quantity: u32,
    pub unit_price_ht_cents: u64,
    pub vat_rate_percent: f64,
    pub vat_cents: u64,
    pub total_ht_cents: u64,
    pub total_cents: u64,
}

#[derive(Clone, Debug)]
pub struct InvoiceSummaryView {
    pub id: u64,
    pub number: String,
    pub customer_name: String,
    pub status: String,
    pub issued_at: String,
    pub total_cents: u64,
    pub pdf_status: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceSummaryPageView {
    pub items: Vec<InvoiceSummaryView>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug)]
pub struct InvoiceDetailView {
    pub id: u64,
    pub number: String,
    pub customer_name: String,
    pub status: String,
    pub issued_at: String,
    pub issuer: InvoiceIssuerView,
    pub recipient: InvoiceRecipientView,
    pub total_ht_cents: u64,
    pub total_vat_cents: u64,
    pub total_cents: u64,
    pub pdf_status: String,
    pub lines: Vec<InvoiceLineView>,
}

impl InvoiceSummaryPageView {
    pub fn new(items: Vec<InvoiceSummaryView>, total: u64, page: u32, page_size: u32) -> Self {
        Self {
            items,
            total,
            page,
            page_size,
        }
    }
}

impl From<InvoiceLine> for InvoiceLineView {
    fn from(value: InvoiceLine) -> Self {
        let total_ht_cents = value.unit_price_ht_cents.saturating_mul(u64::from(value.quantity));
        let total_cents = total_ht_cents.saturating_add(value.vat_cents);

        Self {
            label: value.label,
            quantity: value.quantity,
            unit_price_ht_cents: value.unit_price_ht_cents,
            vat_rate_percent: value.vat_rate_percent,
            vat_cents: value.vat_cents,
            total_ht_cents,
            total_cents,
        }
    }
}

impl From<InvoiceIssuer> for InvoiceIssuerView {
    fn from(value: InvoiceIssuer) -> Self {
        Self {
            legal_name: value.legal_name,
            registration_number: value.registration_number,
            tax_identifier: value.tax_identifier,
            address: value.address,
            phone: value.phone,
            email: value.email,
        }
    }
}

impl From<InvoiceRecipient> for InvoiceRecipientView {
    fn from(value: InvoiceRecipient) -> Self {
        Self {
            name: value.name,
            email: value.email,
            address: value.address,
        }
    }
}

impl From<Invoice> for InvoiceSummaryView {
    fn from(value: Invoice) -> Self {
        Self {
            id: value.id,
            number: value.number,
            customer_name: value.customer_name,
            status: value.status,
            issued_at: value.issued_at,
            total_cents: value.total_cents,
            pdf_status: value.pdf_status,
        }
    }
}

impl From<Invoice> for InvoiceDetailView {
    fn from(value: Invoice) -> Self {
        Self {
            id: value.id,
            number: value.number,
            customer_name: value.customer_name,
            status: value.status,
            issued_at: value.issued_at,
            issuer: InvoiceIssuerView::from(value.issuer),
            recipient: InvoiceRecipientView::from(value.recipient),
            total_ht_cents: value.total_ht_cents,
            total_vat_cents: value.total_vat_cents,
            total_cents: value.total_cents,
            pdf_status: value.pdf_status,
            lines: value.lines.into_iter().map(InvoiceLineView::from).collect(),
        }
    }
}

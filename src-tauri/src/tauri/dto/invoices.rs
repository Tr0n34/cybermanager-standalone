use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchInvoicesQueryDto {
    pub number: Option<String>,
    pub customer: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateManualInvoiceLineDto {
    pub label: String,
    pub quantity: u32,
    pub unit_price_ht_cents: u64,
    pub vat_rate_percent: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateManualInvoiceCommandDto {
    pub customer_name: String,
    pub issuer_legal_name: String,
    pub issuer_registration_number: String,
    pub issuer_tax_identifier: String,
    pub issuer_address: String,
    pub issuer_phone: String,
    pub issuer_email: String,
    pub recipient_name: String,
    pub recipient_email: String,
    pub recipient_address: String,
    pub lines: Vec<CreateManualInvoiceLineDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceIssuerDto {
    pub legal_name: String,
    pub registration_number: String,
    pub tax_identifier: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceRecipientDto {
    pub name: String,
    pub email: String,
    pub address: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceLineDto {
    pub label: String,
    pub quantity: u32,
    pub unit_price_ht_cents: u64,
    pub vat_rate_percent: f64,
    pub vat_cents: u64,
    pub total_ht_cents: u64,
    pub total_cents: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceSummaryDto {
    pub id: u64,
    pub number: String,
    pub customer_name: String,
    pub status: String,
    pub issued_at: String,
    pub total_cents: u64,
    pub pdf_status: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceSummaryPageDto {
    pub items: Vec<InvoiceSummaryDto>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceDetailDto {
    pub id: u64,
    pub number: String,
    pub customer_name: String,
    pub status: String,
    pub issued_at: String,
    pub issuer: InvoiceIssuerDto,
    pub recipient: InvoiceRecipientDto,
    pub total_ht_cents: u64,
    pub total_vat_cents: u64,
    pub total_cents: u64,
    pub pdf_status: String,
    pub lines: Vec<InvoiceLineDto>,
}

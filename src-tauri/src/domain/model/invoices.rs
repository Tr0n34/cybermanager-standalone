#[derive(Clone, Debug)]
pub struct InvoiceIssuer {
    pub legal_name: String,
    pub registration_number: String,
    pub tax_identifier: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceRecipient {
    pub name: String,
    pub email: String,
    pub address: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceLine {
    pub label: String,
    pub quantity: u32,
    pub unit_price_ht_cents: u64,
    pub vat_rate_percent: f64,
    pub vat_cents: u64,
}

#[derive(Clone, Debug)]
pub struct Invoice {
    pub id: u64,
    pub number: String,
    pub customer_name: String,
    pub status: String,
    pub issued_at: String,
    pub issuer: InvoiceIssuer,
    pub recipient: InvoiceRecipient,
    pub total_ht_cents: u64,
    pub total_vat_cents: u64,
    pub total_cents: u64,
    pub lines: Vec<InvoiceLine>,
    pub pdf_status: String,
}

#[derive(Clone, Debug)]
pub struct InvoiceSearchPage {
    pub items: Vec<Invoice>,
    pub total: u64,
}

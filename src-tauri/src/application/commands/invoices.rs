#[derive(Clone, Debug)]
pub struct CreateManualInvoiceLineCommand {
    pub label: String,
    pub quantity: u32,
    pub unit_price_ht_cents: u64,
    pub vat_rate_percent: f64,
}

#[derive(Clone, Debug)]
pub struct CreateManualInvoiceCommand {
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
    pub lines: Vec<CreateManualInvoiceLineCommand>,
}

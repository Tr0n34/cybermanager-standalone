#[derive(Clone, Debug)]
pub struct CreateProductCommand {
    pub name: String,
    pub category: String,
    pub product_type_id: u64,
    pub price_cents: u64,
}

#[derive(Clone, Debug)]
pub struct UpdateProductCommand {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub product_type_id: u64,
    pub price_cents: u64,
}

#[derive(Clone, Debug)]
pub struct CreateProductTypeCommand {
    pub name: String,
    pub vat_rate_percent: f64,
}

#[derive(Clone, Debug)]
pub struct UpdateProductTypeCommand {
    pub id: u64,
    pub name: String,
    pub vat_rate_percent: f64,
}

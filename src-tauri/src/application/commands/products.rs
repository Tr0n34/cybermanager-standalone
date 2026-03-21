#[derive(Clone, Debug)]
pub struct CreateProductCommand {
    pub name: String,
    pub category: String,
    pub price_cents: u64,
}

#[derive(Clone, Debug)]
pub struct UpdateProductCommand {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub price_cents: u64,
}

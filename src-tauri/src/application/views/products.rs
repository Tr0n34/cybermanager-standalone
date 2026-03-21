use crate::domain::model::products::Product;

#[derive(Clone, Debug)]
pub struct ProductView {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub price_cents: u64,
    pub status: String,
}

impl From<Product> for ProductView {
    fn from(product: Product) -> Self {
        Self {
            id: product.id().0,
            name: product.name().to_string(),
            category: product.category().to_string(),
            price_cents: product.price_cents(),
            status: product.status().as_str().to_string(),
        }
    }
}

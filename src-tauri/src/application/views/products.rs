use crate::domain::model::products::{Product, ProductType};

#[derive(Clone, Debug)]
pub struct ProductView {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub product_type_id: u64,
    pub product_type_name: String,
    pub vat_rate_percent: f64,
    pub price_cents: u64,
    pub status: String,
}

#[derive(Clone, Debug)]
pub struct ProductTypeView {
    pub id: u64,
    pub name: String,
    pub vat_rate_percent: f64,
}

impl ProductView {
    pub fn from_product(product: Product, product_type: ProductType) -> Self {
        Self {
            id: product.id().0,
            name: product.name().to_string(),
            category: product.category().to_string(),
            product_type_id: product.product_type_id().0,
            product_type_name: product_type.name().to_string(),
            vat_rate_percent: product_type.vat_rate_percent(),
            price_cents: product.price_cents(),
            status: product.status().as_str().to_string(),
        }
    }
}

impl From<ProductType> for ProductTypeView {
    fn from(product_type: ProductType) -> Self {
        Self {
            id: product_type.id().0,
            name: product_type.name().to_string(),
            vat_rate_percent: product_type.vat_rate_percent(),
        }
    }
}

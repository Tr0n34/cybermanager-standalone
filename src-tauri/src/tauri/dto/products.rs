use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductCommandDto {
    pub name: String,
    pub category: String,
    pub price_cents: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductCommandDto {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub price_cents: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchProductsQueryDto {
    pub term: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductDto {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub price_cents: u64,
    pub status: String,
}

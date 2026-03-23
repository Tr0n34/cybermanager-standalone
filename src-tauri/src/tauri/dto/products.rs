use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductCommandDto {
    pub name: String,
    pub category: String,
    pub product_type_id: u64,
    pub price_cents: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductCommandDto {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub product_type_id: u64,
    pub price_cents: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductTypeCommandDto {
    pub name: String,
    pub vat_rate_percent: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductTypeCommandDto {
    pub id: u64,
    pub name: String,
    pub vat_rate_percent: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchProductTypesQueryDto {
    pub term: Option<String>,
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
    pub product_type_id: u64,
    pub product_type_name: String,
    pub vat_rate_percent: f64,
    pub price_cents: u64,
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductTypeDto {
    pub id: u64,
    pub name: String,
    pub vat_rate_percent: f64,
}

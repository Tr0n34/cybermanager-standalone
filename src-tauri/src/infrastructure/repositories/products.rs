use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::domain::error::DomainError;
use crate::domain::model::products::{
    Product, ProductId, ProductStatus, ProductType, ProductTypeId,
};
use crate::domain::port::products::ProductRepository;

const PRODUCTS_STORE_PATH: &str = "runtime-data/products.json";

#[derive(Serialize, Deserialize)]
struct StoredProductRepository {
    next_id: u64,
    #[serde(default)]
    next_product_type_id: u64,
    products: Vec<StoredProduct>,
    #[serde(default)]
    product_types: Vec<StoredProductType>,
}

#[derive(Serialize, Deserialize)]
struct StoredProduct {
    id: u64,
    name: String,
    category: String,
    #[serde(default)]
    product_type_id: u64,
    price_cents: u64,
    status: String,
}

#[derive(Serialize, Deserialize)]
struct StoredProductType {
    id: u64,
    name: String,
    vat_rate_percent: u32,
}

pub struct InMemoryProductRepository {
    next_id: u64,
    next_product_type_id: u64,
    products: Vec<Product>,
    product_types: Vec<ProductType>,
    store_path: PathBuf,
}

impl Default for InMemoryProductRepository {
    fn default() -> Self {
        let store_path = resolve_store_path(PRODUCTS_STORE_PATH);
        if let Some(repository) = load_repository(&store_path) {
            return Self {
                next_id: repository.next_id,
                next_product_type_id: repository.next_product_type_id,
                products: repository.products,
                product_types: repository.product_types,
                store_path,
            };
        }

        let repository = Self {
            next_id: 1,
            next_product_type_id: 1,
            products: vec![],
            product_types: vec![],
            store_path,
        };
        repository.persist();
        repository
    }
}

impl ProductRepository for InMemoryProductRepository {
    fn next_id(&mut self) -> Result<ProductId, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        self.persist();
        Ok(ProductId(id))
    }

    fn next_product_type_id(&mut self) -> Result<ProductTypeId, DomainError> {
        let id = self.next_product_type_id;
        self.next_product_type_id += 1;
        self.persist();
        Ok(ProductTypeId(id))
    }

    fn save(&mut self, product: Product) -> Result<(), DomainError> {
        if let Some(existing) = self
            .products
            .iter_mut()
            .find(|entry| entry.id() == product.id())
        {
            *existing = product;
            self.persist();
            return Ok(());
        }

        self.products.push(product);
        self.persist();
        Ok(())
    }

    fn save_product_type(&mut self, product_type: ProductType) -> Result<(), DomainError> {
        if let Some(existing) = self
            .product_types
            .iter_mut()
            .find(|entry| entry.id() == product_type.id())
        {
            *existing = product_type;
            self.persist();
            return Ok(());
        }

        self.product_types.push(product_type);
        self.persist();
        Ok(())
    }

    fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, DomainError> {
        Ok(self.products.iter().find(|entry| entry.id() == id).cloned())
    }

    fn find_product_type_by_id(&self, id: ProductTypeId) -> Result<Option<ProductType>, DomainError> {
        Ok(self
            .product_types
            .iter()
            .find(|entry| entry.id() == id)
            .cloned())
    }

    fn search(
        &self,
        term: Option<&str>,
        status: Option<ProductStatus>,
        category: Option<&str>,
    ) -> Result<Vec<Product>, DomainError> {
        let normalized_category = category.map(|value| value.trim().to_lowercase());
        let mut products = self
            .products
            .iter()
            .filter(|product| term.is_none_or(|value| product.matches_term(value)))
            .filter(|product| status.is_none_or(|value| product.status() == value))
            .filter(|product| {
                normalized_category.as_deref().is_none_or(|value| {
                    value.is_empty() || product.category().to_lowercase() == value
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        products.sort_by(|left, right| left.name().cmp(right.name()));
        Ok(products)
    }

    fn search_product_types(&self, term: Option<&str>) -> Result<Vec<ProductType>, DomainError> {
        let normalized_term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let mut product_types = self
            .product_types
            .iter()
            .filter(|entry| {
                normalized_term
                    .as_deref()
                    .is_none_or(|value| entry.name().to_lowercase().contains(value))
            })
            .cloned()
            .collect::<Vec<_>>();
        product_types.sort_by(|left, right| left.name().cmp(right.name()));
        Ok(product_types)
    }

    fn delete(&mut self, id: ProductId) -> Result<bool, DomainError> {
        let previous_len = self.products.len();
        self.products.retain(|product| product.id() != id);
        let deleted = previous_len != self.products.len();
        if deleted {
            self.persist();
        }
        Ok(deleted)
    }

    fn delete_product_type(&mut self, id: ProductTypeId) -> Result<bool, DomainError> {
        let previous_len = self.product_types.len();
        self.product_types.retain(|product_type| product_type.id() != id);
        let deleted = previous_len != self.product_types.len();
        if deleted {
            self.persist();
        }
        Ok(deleted)
    }
}

impl InMemoryProductRepository {
    fn persist(&self) {
        if let Some(parent) = self.store_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let payload = StoredProductRepository {
            next_id: self.next_id,
            next_product_type_id: self.next_product_type_id,
            products: self.products.iter().map(StoredProduct::from).collect(),
            product_types: self.product_types.iter().map(StoredProductType::from).collect(),
        };

        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(&self.store_path, json);
        }
    }
}

impl From<&Product> for StoredProduct {
    fn from(product: &Product) -> Self {
        Self {
            id: product.id().0,
            name: product.name().to_string(),
            category: product.category().to_string(),
            product_type_id: product.product_type_id().0,
            price_cents: product.price_cents(),
            status: product.status().as_str().to_string(),
        }
    }
}

impl From<&ProductType> for StoredProductType {
    fn from(product_type: &ProductType) -> Self {
        Self {
            id: product_type.id().0,
            name: product_type.name().to_string(),
            vat_rate_percent: product_type.vat_rate_percent(),
        }
    }
}

fn load_repository(path: &PathBuf) -> Option<InMemoryProductRepository> {
    let content = fs::read_to_string(path).ok()?;
    let stored = serde_json::from_str::<StoredProductRepository>(&content).ok()?;
    let mut product_types = stored
        .product_types
        .into_iter()
        .map(restore_product_type)
        .collect::<Option<Vec<_>>>()?;
    if product_types.is_empty() && !stored.products.is_empty() {
        product_types.push(ProductType::create(ProductTypeId(1), "Type migre", 20).ok()?);
    }
    let products = stored
        .products
        .into_iter()
        .map(restore_product)
        .collect::<Option<Vec<_>>>()?;

    Some(InMemoryProductRepository {
        next_id: stored.next_id.max(products.iter().map(|product| product.id().0).max().unwrap_or(0) + 1),
        next_product_type_id: stored
            .next_product_type_id
            .max(1)
            .max(product_types.iter().map(|product_type| product_type.id().0).max().unwrap_or(0) + 1),
        products,
        product_types,
        store_path: path.clone(),
    })
}

fn restore_product(stored: StoredProduct) -> Option<Product> {
    let product_type_id = if stored.product_type_id == 0 {
        1
    } else {
        stored.product_type_id
    };
    let mut product = Product::create(
        ProductId(stored.id),
        stored.name,
        stored.category,
        ProductTypeId(product_type_id),
        stored.price_cents,
    )
    .ok()?;

    match ProductStatus::parse(&stored.status).ok()? {
        ProductStatus::Active => {}
        ProductStatus::Disabled => product.disable(),
    }

    Some(product)
}

fn restore_product_type(stored: StoredProductType) -> Option<ProductType> {
    ProductType::create(
        ProductTypeId(stored.id),
        stored.name,
        stored.vat_rate_percent,
    )
    .ok()
}

fn resolve_store_path(relative_path: &str) -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(relative_path)
}

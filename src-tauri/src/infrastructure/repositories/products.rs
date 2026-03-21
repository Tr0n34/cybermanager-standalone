use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::domain::error::DomainError;
use crate::domain::model::products::{Product, ProductId, ProductStatus};
use crate::domain::port::products::ProductRepository;

const PRODUCTS_STORE_PATH: &str = "runtime-data/products.json";

#[derive(Serialize, Deserialize)]
struct StoredProductRepository {
    next_id: u64,
    products: Vec<StoredProduct>,
}

#[derive(Serialize, Deserialize)]
struct StoredProduct {
    id: u64,
    name: String,
    category: String,
    price_cents: u64,
    status: String,
}

pub struct InMemoryProductRepository {
    next_id: u64,
    products: Vec<Product>,
    store_path: PathBuf,
}

impl Default for InMemoryProductRepository {
    fn default() -> Self {
        let store_path = resolve_store_path(PRODUCTS_STORE_PATH);
        if let Some(repository) = load_repository(&store_path) {
            return Self {
                next_id: repository.next_id,
                products: repository.products,
                store_path,
            };
        }

        let repository = Self {
            next_id: 1,
            products: vec![],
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

    fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, DomainError> {
        Ok(self.products.iter().find(|entry| entry.id() == id).cloned())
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

    fn delete(&mut self, id: ProductId) -> Result<bool, DomainError> {
        let previous_len = self.products.len();
        self.products.retain(|product| product.id() != id);
        let deleted = previous_len != self.products.len();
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
            products: self.products.iter().map(StoredProduct::from).collect(),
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
            price_cents: product.price_cents(),
            status: product.status().as_str().to_string(),
        }
    }
}

fn load_repository(path: &PathBuf) -> Option<InMemoryProductRepository> {
    let content = fs::read_to_string(path).ok()?;
    let stored = serde_json::from_str::<StoredProductRepository>(&content).ok()?;
    let products = stored
        .products
        .into_iter()
        .map(restore_product)
        .collect::<Option<Vec<_>>>()?;

    Some(InMemoryProductRepository {
        next_id: stored.next_id.max(products.iter().map(|product| product.id().0).max().unwrap_or(0) + 1),
        products,
        store_path: path.clone(),
    })
}

fn restore_product(stored: StoredProduct) -> Option<Product> {
    let mut product = Product::create(
        ProductId(stored.id),
        stored.name,
        stored.category,
        stored.price_cents,
    )
    .ok()?;

    match ProductStatus::parse(&stored.status).ok()? {
        ProductStatus::Active => {}
        ProductStatus::Disabled => product.disable(),
    }

    Some(product)
}

fn resolve_store_path(relative_path: &str) -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(relative_path)
}

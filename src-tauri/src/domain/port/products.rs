use crate::domain::error::DomainError;
use crate::domain::model::products::{Product, ProductId, ProductStatus};

pub trait ProductRepository {
    fn next_id(&mut self) -> Result<ProductId, DomainError>;
    fn save(&mut self, product: Product) -> Result<(), DomainError>;
    fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, DomainError>;
    fn search(
        &self,
        term: Option<&str>,
        status: Option<ProductStatus>,
        category: Option<&str>,
    ) -> Result<Vec<Product>, DomainError>;
    fn delete(&mut self, id: ProductId) -> Result<bool, DomainError>;
}

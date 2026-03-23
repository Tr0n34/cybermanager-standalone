use crate::domain::error::DomainError;
use crate::domain::model::products::{
    Product, ProductId, ProductStatus, ProductType, ProductTypeId,
};

pub trait ProductRepository {
    fn next_id(&mut self) -> Result<ProductId, DomainError>;
    fn next_product_type_id(&mut self) -> Result<ProductTypeId, DomainError>;
    fn save(&mut self, product: Product) -> Result<(), DomainError>;
    fn save_product_type(&mut self, product_type: ProductType) -> Result<(), DomainError>;
    fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, DomainError>;
    fn find_product_type_by_id(&self, id: ProductTypeId) -> Result<Option<ProductType>, DomainError>;
    fn search(
        &self,
        term: Option<&str>,
        status: Option<ProductStatus>,
        category: Option<&str>,
    ) -> Result<Vec<Product>, DomainError>;
    fn search_product_types(&self, term: Option<&str>) -> Result<Vec<ProductType>, DomainError>;
    fn delete(&mut self, id: ProductId) -> Result<bool, DomainError>;
    fn delete_product_type(&mut self, id: ProductTypeId) -> Result<bool, DomainError>;
}

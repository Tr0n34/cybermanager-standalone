use crate::application::commands::products::{CreateProductCommand, UpdateProductCommand};
use crate::application::error::ApplicationError;
use crate::application::queries::products::SearchProductsQuery;
use crate::application::views::products::ProductView;
use crate::domain::model::products::{Product, ProductId, ProductStatus};
use crate::domain::port::products::ProductRepository;

pub struct CreateProductUseCase;
pub struct UpdateProductUseCase;
pub struct EnableProductUseCase;
pub struct DisableProductUseCase;
pub struct DeleteProductUseCase;
pub struct SearchProductsUseCase;
pub struct GetProductDetailsUseCase;

impl CreateProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        command: CreateProductCommand,
    ) -> Result<ProductView, ApplicationError> {
        let product = Product::create(
            repository.next_id().map_err(ApplicationError::from)?,
            command.name,
            command.category,
            command.price_cents,
        )
        .map_err(ApplicationError::validation)?;
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from(product))
    }
}

impl UpdateProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        command: UpdateProductCommand,
    ) -> Result<ProductView, ApplicationError> {
        let mut product = repository
            .find_by_id(ProductId(command.id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Produit introuvable."))?;
        product
            .update(command.name, command.category, command.price_cents)
            .map_err(ApplicationError::validation)?;
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from(product))
    }
}

impl EnableProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        id: u64,
    ) -> Result<ProductView, ApplicationError> {
        let mut product = repository
            .find_by_id(ProductId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Produit introuvable."))?;
        product.enable();
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from(product))
    }
}

impl DisableProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        id: u64,
    ) -> Result<ProductView, ApplicationError> {
        let mut product = repository
            .find_by_id(ProductId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Produit introuvable."))?;
        product.disable();
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from(product))
    }
}

impl DeleteProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        id: u64,
    ) -> Result<(), ApplicationError> {
        if repository.delete(ProductId(id)).map_err(ApplicationError::from)? {
            Ok(())
        } else {
            Err(ApplicationError::not_found("Produit introuvable."))
        }
    }
}

impl SearchProductsUseCase {
    pub fn execute(
        repository: &impl ProductRepository,
        query: SearchProductsQuery,
    ) -> Result<Vec<ProductView>, ApplicationError> {
        let status = query
            .status
            .as_deref()
            .map(ProductStatus::parse)
            .transpose()
            .map_err(ApplicationError::validation)?;

        Ok(repository
            .search(query.term.as_deref(), status, query.category.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(ProductView::from)
            .collect())
    }
}

impl GetProductDetailsUseCase {
    pub fn execute(
        repository: &impl ProductRepository,
        id: u64,
    ) -> Result<ProductView, ApplicationError> {
        repository
            .find_by_id(ProductId(id))
            .map_err(ApplicationError::from)?
            .map(ProductView::from)
            .ok_or_else(|| ApplicationError::not_found("Produit introuvable."))
    }
}

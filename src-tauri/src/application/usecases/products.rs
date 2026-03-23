use crate::application::commands::products::{
    CreateProductCommand, CreateProductTypeCommand, UpdateProductCommand, UpdateProductTypeCommand,
};
use crate::application::error::ApplicationError;
use crate::application::queries::products::SearchProductsQuery;
use crate::application::views::products::{ProductTypeView, ProductView};
use crate::domain::model::products::{Product, ProductId, ProductStatus, ProductType, ProductTypeId};
use crate::domain::port::products::ProductRepository;

pub struct CreateProductUseCase;
pub struct UpdateProductUseCase;
pub struct EnableProductUseCase;
pub struct DisableProductUseCase;
pub struct DeleteProductUseCase;
pub struct SearchProductsUseCase;
pub struct GetProductDetailsUseCase;
pub struct CreateProductTypeUseCase;
pub struct UpdateProductTypeUseCase;
pub struct DeleteProductTypeUseCase;
pub struct SearchProductTypesUseCase;
pub struct GetProductTypeDetailsUseCase;

impl CreateProductUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        command: CreateProductCommand,
    ) -> Result<ProductView, ApplicationError> {
        let product = Product::create(
            repository.next_id().map_err(ApplicationError::from)?,
            command.name,
            command.category,
            require_product_type(repository, command.product_type_id)?.id(),
            command.price_cents,
        )
        .map_err(ApplicationError::validation)?;
        let product_type = require_product_type(repository, product.product_type_id().0)?;
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from_product(product, product_type))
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
        let product_type = require_product_type(repository, command.product_type_id)?;
        product
            .update(command.name, command.category, product_type.id(), command.price_cents)
            .map_err(ApplicationError::validation)?;
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from_product(product, product_type))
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
        let product_type = require_product_type(repository, product.product_type_id().0)?;
        product.enable();
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from_product(product, product_type))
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
        let product_type = require_product_type(repository, product.product_type_id().0)?;
        product.disable();
        repository.save(product.clone()).map_err(ApplicationError::from)?;
        Ok(ProductView::from_product(product, product_type))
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
            .map(|product| {
                let product_type = require_product_type(repository, product.product_type_id().0)?;
                Ok(ProductView::from_product(product, product_type))
            })
            .collect::<Result<Vec<_>, ApplicationError>>()?)
    }
}

impl GetProductDetailsUseCase {
    pub fn execute(
        repository: &impl ProductRepository,
        id: u64,
    ) -> Result<ProductView, ApplicationError> {
        let product = repository
            .find_by_id(ProductId(id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Produit introuvable."))?;
        let product_type = require_product_type(repository, product.product_type_id().0)?;
        Ok(ProductView::from_product(product, product_type))
    }
}

impl CreateProductTypeUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        command: CreateProductTypeCommand,
    ) -> Result<ProductTypeView, ApplicationError> {
        let product_type = ProductType::create(
            repository.next_product_type_id().map_err(ApplicationError::from)?,
            command.name,
            command.vat_rate_percent,
        )
        .map_err(ApplicationError::validation)?;
        repository
            .save_product_type(product_type.clone())
            .map_err(ApplicationError::from)?;
        Ok(ProductTypeView::from(product_type))
    }
}

impl UpdateProductTypeUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        command: UpdateProductTypeCommand,
    ) -> Result<ProductTypeView, ApplicationError> {
        let mut product_type = repository
            .find_product_type_by_id(ProductTypeId(command.id))
            .map_err(ApplicationError::from)?
            .ok_or_else(|| ApplicationError::not_found("Type de produit introuvable."))?;
        product_type
            .update(command.name, command.vat_rate_percent)
            .map_err(ApplicationError::validation)?;
        repository
            .save_product_type(product_type.clone())
            .map_err(ApplicationError::from)?;
        Ok(ProductTypeView::from(product_type))
    }
}

impl DeleteProductTypeUseCase {
    pub fn execute(
        repository: &mut impl ProductRepository,
        id: u64,
    ) -> Result<(), ApplicationError> {
        if repository
            .delete_product_type(ProductTypeId(id))
            .map_err(ApplicationError::from)?
        {
            Ok(())
        } else {
            Err(ApplicationError::not_found("Type de produit introuvable."))
        }
    }
}

impl SearchProductTypesUseCase {
    pub fn execute(
        repository: &impl ProductRepository,
        term: Option<String>,
    ) -> Result<Vec<ProductTypeView>, ApplicationError> {
        Ok(repository
            .search_product_types(term.as_deref())
            .map_err(ApplicationError::from)?
            .into_iter()
            .map(ProductTypeView::from)
            .collect())
    }
}

impl GetProductTypeDetailsUseCase {
    pub fn execute(
        repository: &impl ProductRepository,
        id: u64,
    ) -> Result<ProductTypeView, ApplicationError> {
        repository
            .find_product_type_by_id(ProductTypeId(id))
            .map_err(ApplicationError::from)?
            .map(ProductTypeView::from)
            .ok_or_else(|| ApplicationError::not_found("Type de produit introuvable."))
    }
}

fn require_product_type(
    repository: &impl ProductRepository,
    product_type_id: u64,
) -> Result<ProductType, ApplicationError> {
    repository
        .find_product_type_by_id(ProductTypeId(product_type_id))
        .map_err(ApplicationError::from)?
        .ok_or_else(|| ApplicationError::validation("Le type de produit est requis."))
}

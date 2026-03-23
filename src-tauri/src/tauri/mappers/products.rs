use crate::application::commands::products::{
    CreateProductCommand, CreateProductTypeCommand, UpdateProductCommand, UpdateProductTypeCommand,
};
use crate::application::queries::products::SearchProductsQuery;
use crate::application::views::products::{ProductTypeView, ProductView};
use crate::tauri::dto::products::{
    CreateProductCommandDto, CreateProductTypeCommandDto, ProductDto, ProductTypeDto,
    SearchProductTypesQueryDto, SearchProductsQueryDto, UpdateProductCommandDto,
    UpdateProductTypeCommandDto,
};

pub fn to_create_product_command(dto: CreateProductCommandDto) -> CreateProductCommand {
    CreateProductCommand {
        name: dto.name,
        category: dto.category,
        product_type_id: dto.product_type_id,
        price_cents: dto.price_cents,
    }
}

pub fn to_update_product_command(dto: UpdateProductCommandDto) -> UpdateProductCommand {
    UpdateProductCommand {
        id: dto.id,
        name: dto.name,
        category: dto.category,
        product_type_id: dto.product_type_id,
        price_cents: dto.price_cents,
    }
}

pub fn to_create_product_type_command(dto: CreateProductTypeCommandDto) -> CreateProductTypeCommand {
    CreateProductTypeCommand {
        name: dto.name,
        vat_rate_percent: dto.vat_rate_percent,
    }
}

pub fn to_update_product_type_command(dto: UpdateProductTypeCommandDto) -> UpdateProductTypeCommand {
    UpdateProductTypeCommand {
        id: dto.id,
        name: dto.name,
        vat_rate_percent: dto.vat_rate_percent,
    }
}

pub fn to_search_products_query(dto: SearchProductsQueryDto) -> SearchProductsQuery {
    SearchProductsQuery {
        term: dto.term,
        status: dto.status,
        category: dto.category,
    }
}

pub fn to_search_product_types_query(dto: SearchProductTypesQueryDto) -> Option<String> {
    dto.term
}

pub fn to_product_dto(view: ProductView) -> ProductDto {
    ProductDto {
        id: view.id,
        name: view.name,
        category: view.category,
        product_type_id: view.product_type_id,
        product_type_name: view.product_type_name,
        vat_rate_percent: view.vat_rate_percent,
        price_cents: view.price_cents,
        status: view.status,
    }
}

pub fn to_product_type_dto(view: ProductTypeView) -> ProductTypeDto {
    ProductTypeDto {
        id: view.id,
        name: view.name,
        vat_rate_percent: view.vat_rate_percent,
    }
}

use crate::application::commands::products::{CreateProductCommand, UpdateProductCommand};
use crate::application::queries::products::SearchProductsQuery;
use crate::application::views::products::ProductView;
use crate::tauri::dto::products::{
    CreateProductCommandDto, ProductDto, SearchProductsQueryDto, UpdateProductCommandDto,
};

pub fn to_create_product_command(dto: CreateProductCommandDto) -> CreateProductCommand {
    CreateProductCommand {
        name: dto.name,
        category: dto.category,
        price_cents: dto.price_cents,
    }
}

pub fn to_update_product_command(dto: UpdateProductCommandDto) -> UpdateProductCommand {
    UpdateProductCommand {
        id: dto.id,
        name: dto.name,
        category: dto.category,
        price_cents: dto.price_cents,
    }
}

pub fn to_search_products_query(dto: SearchProductsQueryDto) -> SearchProductsQuery {
    SearchProductsQuery {
        term: dto.term,
        status: dto.status,
        category: dto.category,
    }
}

pub fn to_product_dto(view: ProductView) -> ProductDto {
    ProductDto {
        id: view.id,
        name: view.name,
        category: view.category,
        price_cents: view.price_cents,
        status: view.status,
    }
}

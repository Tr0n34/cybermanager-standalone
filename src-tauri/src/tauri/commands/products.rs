use tauri::State;

use crate::application::usecases::products::{
    CreateProductUseCase, DeleteProductUseCase, DisableProductUseCase, EnableProductUseCase,
    GetProductDetailsUseCase, SearchProductsUseCase, UpdateProductUseCase,
};
use crate::tauri::dto::products::{
    CreateProductCommandDto, ProductDto, SearchProductsQueryDto, UpdateProductCommandDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::products::{
    to_create_product_command, to_product_dto, to_search_products_query, to_update_product_command,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_products(
    state: State<'_, AppState>,
    query: SearchProductsQueryDto,
) -> Result<Vec<ProductDto>, TransportErrorDto> {
    let repository = state.products_repository().map_err(to_transport_error_dto)?;
    SearchProductsUseCase::execute(&*repository, to_search_products_query(query))
        .map(|products| products.into_iter().map(to_product_dto).collect())
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_product_details(
    state: State<'_, AppState>,
    id: u64,
) -> Result<ProductDto, TransportErrorDto> {
    let repository = state.products_repository().map_err(to_transport_error_dto)?;
    GetProductDetailsUseCase::execute(&*repository, id)
        .map(to_product_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn create_product(
    state: State<'_, AppState>,
    command: CreateProductCommandDto,
) -> Result<ProductDto, TransportErrorDto> {
    let mut repository = state.products_repository().map_err(to_transport_error_dto)?;
    CreateProductUseCase::execute(&mut *repository, to_create_product_command(command))
        .map(to_product_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn update_product(
    state: State<'_, AppState>,
    command: UpdateProductCommandDto,
) -> Result<ProductDto, TransportErrorDto> {
    let mut repository = state.products_repository().map_err(to_transport_error_dto)?;
    UpdateProductUseCase::execute(&mut *repository, to_update_product_command(command))
        .map(to_product_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn enable_product(
    state: State<'_, AppState>,
    id: u64,
) -> Result<ProductDto, TransportErrorDto> {
    let mut repository = state.products_repository().map_err(to_transport_error_dto)?;
    EnableProductUseCase::execute(&mut *repository, id)
        .map(to_product_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn disable_product(
    state: State<'_, AppState>,
    id: u64,
) -> Result<ProductDto, TransportErrorDto> {
    let mut repository = state.products_repository().map_err(to_transport_error_dto)?;
    DisableProductUseCase::execute(&mut *repository, id)
        .map(to_product_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn delete_product(state: State<'_, AppState>, id: u64) -> Result<(), TransportErrorDto> {
    let mut repository = state.products_repository().map_err(to_transport_error_dto)?;
    DeleteProductUseCase::execute(&mut *repository, id).map_err(to_transport_error_dto)
}

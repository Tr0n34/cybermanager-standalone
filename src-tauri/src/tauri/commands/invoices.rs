use tauri::State;

use crate::application::usecases::invoices::{
    CancelInvoiceUseCase, CreateManualInvoiceUseCase, DeleteInvoiceUseCase, GetInvoiceDetailUseCase,
    ReissueInvoicePdfUseCase, SearchInvoicesUseCase,
};
use crate::application::error::ApplicationError;
use crate::infrastructure::adapters::invoices_pdf::{open_pdf, render_invoice_pdf};
use crate::tauri::dto::invoices::{
    CreateManualInvoiceCommandDto, InvoiceDetailDto, InvoiceSummaryPageDto, SearchInvoicesQueryDto,
};
use crate::tauri::dto::shared::TransportErrorDto;
use crate::tauri::mappers::invoices::{
    to_create_manual_invoice_command, to_invoice_detail_dto, to_invoice_summary_page_dto,
    to_search_invoices_query,
};
use crate::tauri::mappers::shared::to_transport_error_dto;
use crate::tauri::state::AppState;

#[::tauri::command]
pub fn search_invoices(
    state: State<'_, AppState>,
    query: SearchInvoicesQueryDto,
) -> Result<InvoiceSummaryPageDto, TransportErrorDto> {
    let repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    SearchInvoicesUseCase::execute(&*repository, to_search_invoices_query(query))
        .map(to_invoice_summary_page_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn get_invoice_detail(
    state: State<'_, AppState>,
    id: u64,
) -> Result<InvoiceDetailDto, TransportErrorDto> {
    let repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    GetInvoiceDetailUseCase::execute(&*repository, id)
        .map(to_invoice_detail_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn create_manual_invoice(
    state: State<'_, AppState>,
    command: CreateManualInvoiceCommandDto,
) -> Result<InvoiceDetailDto, TransportErrorDto> {
    let mut repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    CreateManualInvoiceUseCase::execute(&mut *repository, to_create_manual_invoice_command(command))
        .map(to_invoice_detail_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn cancel_invoice(
    state: State<'_, AppState>,
    id: u64,
) -> Result<InvoiceDetailDto, TransportErrorDto> {
    let mut repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    CancelInvoiceUseCase::execute(&mut *repository, id)
        .map(to_invoice_detail_dto)
        .map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn delete_invoice(state: State<'_, AppState>, id: u64) -> Result<(), TransportErrorDto> {
    let mut repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    DeleteInvoiceUseCase::execute(&mut *repository, id).map_err(to_transport_error_dto)
}

#[::tauri::command]
pub fn reissue_invoice_pdf(
    state: State<'_, AppState>,
    id: u64,
) -> Result<String, TransportErrorDto> {
    let repository = state.invoices_repository().map_err(to_transport_error_dto)?;
    let invoice = ReissueInvoicePdfUseCase::execute(&*repository, id).map_err(to_transport_error_dto)?;
    let pdf_path = render_invoice_pdf(&invoice)
        .map_err(|message| to_transport_error_dto(ApplicationError::infrastructure("INVOICE_PDF_RENDER_ERROR", message)))?;
    open_pdf(&pdf_path)
        .map_err(|message| to_transport_error_dto(ApplicationError::infrastructure("INVOICE_PDF_OPEN_ERROR", message)))?;
    Ok(pdf_path.to_string_lossy().to_string())
}

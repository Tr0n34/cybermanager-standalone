use crate::domain::error::DomainError;
use crate::domain::model::invoices::{Invoice, InvoiceSearchPage};

pub trait InvoiceRepository {
    fn search(
        &self,
        number: Option<&str>,
        customer: Option<&str>,
        status: Option<&str>,
        start_date: Option<&str>,
        end_date: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> Result<InvoiceSearchPage, DomainError>;
    fn find_by_id(&self, id: u64) -> Result<Option<Invoice>, DomainError>;
    fn save(&mut self, invoice: Invoice) -> Result<Invoice, DomainError>;
    fn delete(&mut self, id: u64) -> Result<(), DomainError>;
    fn next_id(&mut self) -> Result<u64, DomainError>;
}

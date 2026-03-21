use crate::domain::error::DomainError;
use crate::domain::model::invoices::{Invoice, InvoiceLine};
use crate::domain::port::invoices::InvoiceRepository;

pub struct InMemoryInvoiceRepository {
    next_id: u64,
    invoices: Vec<Invoice>,
}

impl Default for InMemoryInvoiceRepository {
    fn default() -> Self {
        Self {
            next_id: 1,
            invoices: vec![],
        }
    }
}

impl InvoiceRepository for InMemoryInvoiceRepository {
    fn search(
        &self,
        number: Option<&str>,
        customer: Option<&str>,
        status: Option<&str>,
        _start_date: Option<&str>,
        _end_date: Option<&str>,
    ) -> Result<Vec<Invoice>, DomainError> {
        let number = number.unwrap_or_default().to_lowercase();
        let customer = customer.unwrap_or_default().to_lowercase();
        let status = status.unwrap_or_default().to_uppercase();
        Ok(self.invoices
            .iter()
            .filter(|invoice| number.is_empty() || invoice.number.to_lowercase().contains(&number))
            .filter(|invoice| customer.is_empty() || invoice.customer_name.to_lowercase().contains(&customer))
            .filter(|invoice| status.is_empty() || invoice.status == status)
            .cloned()
            .collect())
    }

    fn find_by_id(&self, id: u64) -> Result<Option<Invoice>, DomainError> {
        Ok(self.invoices.iter().find(|invoice| invoice.id == id).cloned())
    }

    fn save(&mut self, invoice: Invoice) -> Result<Invoice, DomainError> {
        if let Some(existing) = self.invoices.iter_mut().find(|entry| entry.id == invoice.id) {
            *existing = invoice.clone();
            return Ok(invoice);
        }
        self.invoices.push(invoice.clone());
        Ok(invoice)
    }

    fn next_id(&mut self) -> Result<u64, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        Ok(id)
    }
}

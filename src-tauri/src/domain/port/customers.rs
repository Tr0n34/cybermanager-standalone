use crate::domain::error::DomainError;
use crate::domain::model::customers::{Customer, CustomerId, CustomerType};

pub trait CustomerRepository {
    fn next_id(&mut self) -> Result<CustomerId, DomainError>;
    fn save(&mut self, customer: Customer) -> Result<(), DomainError>;
    fn find_by_id(&self, id: CustomerId) -> Result<Option<Customer>, DomainError>;
    fn find_by_name(&self, full_name: &str) -> Result<Option<Customer>, DomainError>;
    fn search(
        &self,
        term: Option<&str>,
        customer_type: Option<CustomerType>,
    ) -> Result<Vec<Customer>, DomainError>;
}

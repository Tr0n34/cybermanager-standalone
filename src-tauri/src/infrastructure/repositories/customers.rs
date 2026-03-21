use crate::domain::error::DomainError;
use crate::domain::model::customers::{
    Customer, CustomerId, CustomerType,
};
use crate::domain::port::customers::CustomerRepository;

pub struct InMemoryCustomerRepository {
    next_id: u64,
    customers: Vec<Customer>,
}

impl Default for InMemoryCustomerRepository {
    fn default() -> Self {
        Self {
            next_id: 1,
            customers: vec![],
        }
    }
}

impl CustomerRepository for InMemoryCustomerRepository {
    fn next_id(&mut self) -> Result<CustomerId, DomainError> {
        let id = self.next_id;
        self.next_id += 1;
        Ok(CustomerId(id))
    }

    fn save(&mut self, customer: Customer) -> Result<(), DomainError> {
        if let Some(existing) = self
            .customers
            .iter_mut()
            .find(|entry| entry.id() == customer.id())
        {
            *existing = customer;
            return Ok(());
        }

        self.customers.push(customer);
        Ok(())
    }

    fn find_by_id(&self, id: CustomerId) -> Result<Option<Customer>, DomainError> {
        Ok(self.customers
            .iter()
            .find(|entry| entry.id() == id)
            .cloned())
    }

    fn find_by_name(&self, full_name: &str) -> Result<Option<Customer>, DomainError> {
        Ok(self.customers
            .iter()
            .find(|entry| entry.full_name().eq_ignore_ascii_case(full_name.trim()))
            .cloned())
    }

    fn search(
        &self,
        term: Option<&str>,
        customer_type: Option<CustomerType>,
    ) -> Result<Vec<Customer>, DomainError> {
        let mut customers = self
            .customers
            .iter()
            .filter(|customer| term.is_none_or(|value| customer.matches_term(value)))
            .filter(|customer| customer_type.is_none_or(|value| customer.customer_type() == value))
            .cloned()
            .collect::<Vec<_>>();
        customers.sort_by(|left, right| left.full_name().cmp(right.full_name()));
        Ok(customers)
    }
}

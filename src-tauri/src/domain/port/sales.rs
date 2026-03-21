use crate::domain::error::DomainError;
use crate::domain::model::sales::{DebtRecord, PricingRule, SaleRecord};

pub trait SalesRepository {
    fn pricing_rules(&self) -> Result<Vec<PricingRule>, DomainError>;
    fn replace_pricing_rules(&mut self, rules: Vec<PricingRule>) -> Result<Vec<PricingRule>, DomainError>;
    fn sales_of_day(
        &self,
        date: Option<&str>,
        term: Option<&str>,
        sale_type: Option<&str>,
    ) -> Result<Vec<SaleRecord>, DomainError>;
    fn find_sale_by_id(&self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError>;
    fn add_sale(&mut self, sale: SaleRecord) -> Result<SaleRecord, DomainError>;
    fn delete_sale(&mut self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError>;
    fn update_sale_debt_state(
        &mut self,
        sale_id: u64,
        debt_created: bool,
    ) -> Result<Option<SaleRecord>, DomainError>;
    fn next_sale_id(&mut self) -> Result<u64, DomainError>;
    fn open_debts(&self, term: Option<&str>) -> Result<Vec<DebtRecord>, DomainError>;
    fn debts_of_period(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        term: Option<&str>,
    ) -> Result<Vec<DebtRecord>, DomainError>;
    fn settle_debt(&mut self, debt_id: u64) -> Result<Option<DebtRecord>, DomainError>;
    fn add_debt(&mut self, debt: DebtRecord) -> Result<DebtRecord, DomainError>;
    fn remove_open_debt_for_sale(&mut self, sale_id: u64) -> Result<Option<DebtRecord>, DomainError>;
    fn next_debt_id(&mut self) -> Result<u64, DomainError>;
}

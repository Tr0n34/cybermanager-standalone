use crate::domain::error::DomainError;
use crate::domain::model::sales::{DebtRecord, PricingRule, SaleRecord};
use crate::domain::port::sales::SalesRepository;

pub struct InMemorySalesRepository {
    next_sale_id: u64,
    next_debt_id: u64,
    pricing_rules: Vec<PricingRule>,
    sales: Vec<SaleRecord>,
    debts: Vec<DebtRecord>,
}

impl Default for InMemorySalesRepository {
    fn default() -> Self {
        Self {
            next_sale_id: 1,
            next_debt_id: 1,
            pricing_rules: vec![],
            sales: vec![],
            debts: vec![],
        }
    }
}

impl SalesRepository for InMemorySalesRepository {
    fn pricing_rules(&self) -> Result<Vec<PricingRule>, DomainError> { Ok(self.pricing_rules.clone()) }
    fn replace_pricing_rules(&mut self, mut rules: Vec<PricingRule>) -> Result<Vec<PricingRule>, DomainError> {
        rules.sort_by_key(|rule| rule.duration_minutes);
        self.pricing_rules = rules.clone();
        Ok(rules)
    }
    fn sales_of_day(&self, date: Option<&str>, term: Option<&str>, sale_type: Option<&str>) -> Result<Vec<SaleRecord>, DomainError> {
        let date = date.unwrap_or("2026-03-16");
        let term = term.unwrap_or_default().to_lowercase();
        let sale_type = sale_type.unwrap_or_default().to_uppercase();
        Ok(self.sales.iter().filter(|sale| sale.created_at == date)
            .filter(|sale| term.is_empty() || sale.customer_name.to_lowercase().contains(&term) || sale.label.to_lowercase().contains(&term))
            .filter(|sale| sale_type.is_empty() || sale.sale_type == sale_type)
            .cloned().collect())
    }
    fn add_sale(&mut self, sale: SaleRecord) -> Result<SaleRecord, DomainError> {
        self.sales.push(sale.clone());
        Ok(sale)
    }
    fn find_sale_by_id(&self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError> {
        Ok(self.sales.iter().find(|sale| sale.id == sale_id).cloned())
    }
    fn delete_sale(&mut self, sale_id: u64) -> Result<Option<SaleRecord>, DomainError> {
        Ok(self.sales
            .iter()
            .position(|sale| sale.id == sale_id)
            .map(|index| self.sales.remove(index)))
    }
    fn update_sale_debt_state(&mut self, sale_id: u64, debt_created: bool) -> Result<Option<SaleRecord>, DomainError> {
        Ok(self.sales.iter_mut().find(|sale| sale.id == sale_id).map(|sale| {
            sale.debt_created = debt_created;
            sale.clone()
        }))
    }
    fn next_sale_id(&mut self) -> Result<u64, DomainError> { let id=self.next_sale_id; self.next_sale_id +=1; Ok(id) }
    fn open_debts(&self, term: Option<&str>) -> Result<Vec<DebtRecord>, DomainError> {
        let term = term.unwrap_or_default().to_lowercase();
        Ok(self.debts.iter().filter(|debt| debt.status=="OPEN")
            .filter(|debt| term.is_empty() || debt.customer_name.to_lowercase().contains(&term) || debt.label.to_lowercase().contains(&term))
            .cloned().collect())
    }
    fn debts_of_period(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        term: Option<&str>,
    ) -> Result<Vec<DebtRecord>, DomainError> {
        let term = term.unwrap_or_default().to_lowercase();
        let date_from = date_from.and_then(parse_iso_date);
        let date_to = date_to.and_then(parse_iso_date);

        Ok(self.debts.iter()
            .filter(|debt| {
                let created = parse_debt_datetime(&debt.created_at);
                let in_from = date_from.is_none_or(|from| created.date() >= from);
                let in_to = date_to.is_none_or(|to| created.date() < to);
                in_from && in_to
            })
            .filter(|debt| term.is_empty() || debt.customer_name.to_lowercase().contains(&term) || debt.label.to_lowercase().contains(&term))
            .cloned()
            .collect())
    }
    fn settle_debt(&mut self, debt_id: u64) -> Result<Option<DebtRecord>, DomainError> {
        Ok(self.debts.iter_mut().find(|debt| debt.id == debt_id).map(|debt| {
            debt.status = "SETTLED".to_string();
            debt.clone()
        }))
    }
    fn add_debt(&mut self, debt: DebtRecord) -> Result<DebtRecord, DomainError> {
        self.debts.push(debt.clone());
        Ok(debt)
    }
    fn remove_open_debt_for_sale(&mut self, sale_id: u64) -> Result<Option<DebtRecord>, DomainError> {
        Ok(self.debts
            .iter()
            .position(|debt| debt.sale_id == Some(sale_id) && debt.status == "OPEN")
            .map(|index| self.debts.remove(index)))
    }
    fn next_debt_id(&mut self) -> Result<u64, DomainError> { let id=self.next_debt_id; self.next_debt_id +=1; Ok(id) }
}

fn parse_iso_date(value: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

fn parse_debt_datetime(value: &str) -> chrono::NaiveDateTime {
    chrono::NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(value, "%d/%m/%Y %H:%M"))
        .unwrap_or_else(|_| chrono::Local::now().naive_local())
}

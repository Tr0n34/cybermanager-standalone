#[derive(Clone, Debug)]
pub struct ReportingCustomer {
    pub id: u64,
    pub name: String,
    pub customer_type: String,
    pub total_minutes: u32,
    pub sales_total_cents: u64,
    pub debt_total_cents: u64,
    pub collected_total_cents: u64,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct SearchCustomersQuery {
    pub term: Option<String>,
    pub customer_type: Option<String>,
}

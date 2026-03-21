#[derive(Clone, Debug)]
pub struct SearchSalesQuery {
    pub date: Option<String>,
    pub term: Option<String>,
    pub sale_type: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SearchDebtsQuery {
    pub term: Option<String>,
}

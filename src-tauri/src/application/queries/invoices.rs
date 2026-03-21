#[derive(Clone, Debug)]
pub struct SearchInvoicesQuery {
    pub number: Option<String>,
    pub customer: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

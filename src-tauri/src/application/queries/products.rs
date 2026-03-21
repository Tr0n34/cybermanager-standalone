#[derive(Clone, Debug)]
pub struct SearchProductsQuery {
    pub term: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
}

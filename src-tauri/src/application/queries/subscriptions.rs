#[derive(Clone, Debug)]
pub struct SearchSubscriptionOffersQuery {
    pub term: Option<String>,
    pub status: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SearchUsersQuery {
    pub term: Option<String>,
    pub status: Option<String>,
}

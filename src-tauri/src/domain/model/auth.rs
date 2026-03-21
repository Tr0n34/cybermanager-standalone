#[derive(Clone, Debug)]
pub struct AuthSession {
    pub username: String,
    pub display_name: String,
    pub roles: Vec<String>,
    pub authenticated: bool,
}

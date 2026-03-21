#[derive(Clone, Debug)]
pub struct UpdateUserCommand {
    pub id: u64,
    pub full_name: String,
    pub email: String,
    pub roles: Vec<String>,
}

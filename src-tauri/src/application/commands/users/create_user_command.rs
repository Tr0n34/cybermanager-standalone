#[derive(Clone, Debug)]
pub struct CreateUserCommand {
    pub full_name: String,
    pub email: String,
    pub roles: Vec<String>,
}

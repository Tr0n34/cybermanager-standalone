use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserCommandDto {
    pub full_name: String,
    pub email: String,
    pub roles: Vec<String>,
}

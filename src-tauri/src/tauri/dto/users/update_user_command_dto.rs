use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserCommandDto {
    pub id: u64,
    pub full_name: String,
    pub email: String,
    pub roles: Vec<String>,
}

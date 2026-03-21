use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: u64,
    pub full_name: String,
    pub email: String,
    pub roles: Vec<String>,
    pub status: String,
}

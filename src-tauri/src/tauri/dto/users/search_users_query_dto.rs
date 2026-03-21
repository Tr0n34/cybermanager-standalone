use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchUsersQueryDto {
    pub term: Option<String>,
    pub status: Option<String>,
}

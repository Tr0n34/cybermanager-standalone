use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSessionsQueryDto {
    pub term: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartSessionCommandDto {
    pub customer_name: String,
    pub customer_type: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionCommentCommandDto {
    pub id: u64,
    pub comment: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionWorkstationCommandDto {
    pub id: u64,
    pub workstation_id: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDto {
    pub id: u64,
    pub customer_name: String,
    pub customer_email: Option<String>,
    pub customer_phone: Option<String>,
    pub customer_type: String,
    pub workstation_id: Option<u64>,
    pub workstation_name: Option<String>,
    pub comment: String,
    pub state: String,
    pub credit_minutes: i32,
    pub amount_due_cents: u64,
    pub consumed_seconds: u32,
    pub consumed_minutes: u32,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub paused: bool,
}

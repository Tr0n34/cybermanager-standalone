use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransportErrorDto {
    pub code: &'static str,
    pub message: String,
    pub status: u16,
    pub timestamp: String,
}

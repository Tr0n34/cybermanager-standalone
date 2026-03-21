use std::time::{SystemTime, UNIX_EPOCH};

use crate::application::error::ApplicationError;
use crate::tauri::dto::shared::TransportErrorDto;

pub fn to_transport_error_dto(error: ApplicationError) -> TransportErrorDto {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string());

    TransportErrorDto {
        code: error.code,
        message: error.message,
        status: error.status,
        timestamp,
    }
}

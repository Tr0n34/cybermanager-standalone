use crate::domain::error::DomainError;

use super::error_catalog::find_error_definition;

#[derive(Clone, Debug)]
pub struct ApplicationError {
    pub code: &'static str,
    pub message: String,
    pub status: u16,
}

impl ApplicationError {
    pub fn pricing_not_configured(message: impl Into<String>) -> Self {
        Self::from_code_with_message("PRICING_NOT_CONFIGURED", message.into(), 409)
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::from_code_with_message("SERVICE_UNAVAILABLE", message.into(), 503)
    }

    pub fn infrastructure(code: &'static str, message: impl Into<String>) -> Self {
        Self::from_code_with_message(code, message.into(), 500)
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::from_code_with_message("VALIDATION_ERROR", message.into(), 400)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::from_code_with_message("CONFLICT", message.into(), 409)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::from_code_with_message("NOT_FOUND", message.into(), 404)
    }

    fn from_code_with_message(code: &'static str, message: String, default_status: u16) -> Self {
        if let Some(definition) = find_error_definition(code) {
            return Self {
                code,
                message: if message.trim().is_empty() {
                    definition.message.clone()
                } else {
                    message
                },
                status: definition.status,
            };
        }

        Self {
            code,
            message,
            status: default_status,
        }
    }
}

impl From<DomainError> for ApplicationError {
    fn from(value: DomainError) -> Self {
        match value.code {
            "PRICING_NOT_CONFIGURED" => Self::pricing_not_configured(value.message),
            "VALIDATION_ERROR" => Self::validation(value.message),
            "CONFLICT" => Self::conflict(value.message),
            "NOT_FOUND" => Self::not_found(value.message),
            "SERVICE_UNAVAILABLE" => Self::service_unavailable(value.message),
            other => Self::infrastructure(other, value.message),
        }
    }
}

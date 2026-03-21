use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct ErrorDefinition {
    pub message: String,
    pub status: u16,
}

static ERROR_CATALOG: OnceLock<HashMap<String, ErrorDefinition>> = OnceLock::new();

pub fn install_error_catalog(entries: HashMap<String, ErrorDefinition>) -> Result<(), String> {
    ERROR_CATALOG
        .set(entries)
        .map_err(|_| "Le catalogue d'erreurs est deja initialise.".to_string())
}

pub fn find_error_definition(code: &str) -> Option<&'static ErrorDefinition> {
    ERROR_CATALOG.get().and_then(|catalog| catalog.get(code))
}

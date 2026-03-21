use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::application::error_catalog::ErrorDefinition;

#[derive(Deserialize)]
struct ErrorCatalogFile {
    errors: HashMap<String, ErrorEntry>,
}

#[derive(Deserialize)]
struct ErrorEntry {
    message: String,
    status: u16,
}

pub fn load_error_catalog() -> Result<HashMap<String, ErrorDefinition>, String> {
    let path = candidate_error_catalog_files()
        .into_iter()
        .find(|candidate| candidate.exists())
        .ok_or_else(|| "Le fichier config/errors.json est introuvable.".to_string())?;

    let content = fs::read_to_string(&path)
        .map_err(|error| format!("Lecture du catalogue d'erreurs impossible ({path:?}): {error}"))?;
    let parsed: ErrorCatalogFile = serde_json::from_str(&content)
        .map_err(|error| format!("Parsing du catalogue d'erreurs impossible ({path:?}): {error}"))?;

    Ok(parsed
        .errors
        .into_iter()
        .map(|(code, entry)| {
            (
                code,
                ErrorDefinition {
                    message: entry.message,
                    status: entry.status,
                },
            )
        })
        .collect())
}

fn candidate_error_catalog_files() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(current_dir) = env::current_dir() {
        push_error_catalog_locations(&mut candidates, &current_dir);
        if let Some(parent) = current_dir.parent() {
            push_error_catalog_locations(&mut candidates, parent);
        }
    }

    if let Ok(executable_path) = env::current_exe()
        && let Some(executable_dir) = executable_path.parent()
    {
        push_error_catalog_locations(&mut candidates, executable_dir);
        if let Some(parent) = executable_dir.parent() {
            push_error_catalog_locations(&mut candidates, parent);
        }
    }

    candidates
}

fn push_error_catalog_locations(candidates: &mut Vec<PathBuf>, base_dir: &Path) {
    let root_catalog = base_dir.join("config").join("errors.json");
    let src_tauri_catalog = base_dir.join("src-tauri").join("config").join("errors.json");

    if !candidates.contains(&root_catalog) {
        candidates.push(root_catalog);
    }
    if !candidates.contains(&src_tauri_catalog) {
        candidates.push(src_tauri_catalog);
    }
}

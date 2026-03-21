use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: Option<String>,
}

impl AppConfig {
    pub fn from_environment() -> Self {
        load_app_config_from_external_file()
    }

    pub fn is_database_configured(&self) -> bool {
        self.database_url
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
    }
}

fn load_app_config_from_external_file() -> AppConfig {
    let database_url = candidate_config_files()
        .into_iter()
        .find_map(|path| read_config_value(&path, "CYBERMANAGER_DATABASE_URL"));

    AppConfig { database_url }
}

fn candidate_config_files() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(current_dir) = env::current_dir() {
        push_config_locations(&mut candidates, &current_dir);
        if let Some(parent) = current_dir.parent() {
            push_config_locations(&mut candidates, parent);
        }
    }

    if let Ok(executable_path) = env::current_exe()
        && let Some(executable_dir) = executable_path.parent()
    {
        push_config_locations(&mut candidates, executable_dir);
        if let Some(parent) = executable_dir.parent() {
            push_config_locations(&mut candidates, parent);
        }
    }

    candidates
}

fn push_config_locations(candidates: &mut Vec<PathBuf>, base_dir: &std::path::Path) {
    let root_config = base_dir.join("config").join("cybermanager.conf");
    let src_tauri_config = base_dir
        .join("src-tauri")
        .join("config")
        .join("cybermanager.conf");

    if !candidates.contains(&root_config) {
        candidates.push(root_config);
    }
    if !candidates.contains(&src_tauri_config) {
        candidates.push(src_tauri_config);
    }
}

fn read_config_value(path: &PathBuf, expected_key: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            if key.trim() != expected_key {
                return None;
            }
            let normalized = value.trim().trim_matches('"').trim_matches('\'').to_string();
            (!normalized.is_empty()).then_some(normalized)
        })
}

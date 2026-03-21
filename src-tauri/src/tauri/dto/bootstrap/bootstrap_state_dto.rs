use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureSummaryDto {
    pub code: &'static str,
    pub title: &'static str,
    pub bounded_context: &'static str,
    pub area_key: &'static str,
    pub status: &'static str,
    pub document_path: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundedContextSummaryDto {
    pub name: &'static str,
    pub focus: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceMetricDto {
    pub label: &'static str,
    pub value: &'static str,
    pub tone: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceAreaDto {
    pub key: &'static str,
    pub label: &'static str,
    pub route: &'static str,
    pub bounded_context: &'static str,
    pub maturity: &'static str,
    pub implemented_feature_count: usize,
    pub primary_action: &'static str,
    pub highlights: Vec<&'static str>,
    pub operational_checks: Vec<&'static str>,
    pub metrics: Vec<WorkspaceMetricDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapStateDto {
    pub application_name: &'static str,
    pub shell_version: &'static str,
    pub tauri_available: bool,
    pub database_configured: bool,
    pub bounded_contexts: Vec<BoundedContextSummaryDto>,
    pub workspace_areas: Vec<WorkspaceAreaDto>,
    pub features: Vec<FeatureSummaryDto>,
}

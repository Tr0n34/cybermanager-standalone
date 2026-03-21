#[derive(Clone, Debug)]
pub struct FeatureSummaryView {
    pub code: &'static str,
    pub title: &'static str,
    pub bounded_context: &'static str,
    pub area_key: &'static str,
    pub status: &'static str,
    pub document_path: &'static str,
}

#[derive(Clone, Debug)]
pub struct BoundedContextSummaryView {
    pub name: &'static str,
    pub focus: &'static str,
}

#[derive(Clone, Debug)]
pub struct WorkspaceMetricView {
    pub label: &'static str,
    pub value: &'static str,
    pub tone: &'static str,
}

#[derive(Clone, Debug)]
pub struct WorkspaceAreaView {
    pub key: &'static str,
    pub label: &'static str,
    pub route: &'static str,
    pub bounded_context: &'static str,
    pub maturity: &'static str,
    pub implemented_feature_count: usize,
    pub primary_action: &'static str,
    pub highlights: Vec<&'static str>,
    pub operational_checks: Vec<&'static str>,
    pub metrics: Vec<WorkspaceMetricView>,
}

#[derive(Clone, Debug)]
pub struct BootstrapStateView {
    pub application_name: &'static str,
    pub shell_version: &'static str,
    pub tauri_available: bool,
    pub database_configured: bool,
    pub bounded_contexts: Vec<BoundedContextSummaryView>,
    pub workspace_areas: Vec<WorkspaceAreaView>,
    pub features: Vec<FeatureSummaryView>,
}

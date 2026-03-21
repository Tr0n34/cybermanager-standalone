use crate::application::views::bootstrap::BootstrapStateView;
use crate::tauri::dto::bootstrap::{
    BootstrapStateDto, BoundedContextSummaryDto, FeatureSummaryDto, WorkspaceAreaDto,
    WorkspaceMetricDto,
};

pub fn to_bootstrap_state_dto(view: BootstrapStateView) -> BootstrapStateDto {
    BootstrapStateDto {
        application_name: view.application_name,
        shell_version: view.shell_version,
        tauri_available: view.tauri_available,
        database_configured: view.database_configured,
        bounded_contexts: view
            .bounded_contexts
            .into_iter()
            .map(|context| BoundedContextSummaryDto {
                name: context.name,
                focus: context.focus,
            })
            .collect(),
        workspace_areas: view
            .workspace_areas
            .into_iter()
            .map(|area| WorkspaceAreaDto {
                key: area.key,
                label: area.label,
                route: area.route,
                bounded_context: area.bounded_context,
                maturity: area.maturity,
                implemented_feature_count: area.implemented_feature_count,
                primary_action: area.primary_action,
                highlights: area.highlights,
                operational_checks: area.operational_checks,
                metrics: area
                    .metrics
                    .into_iter()
                    .map(|metric| WorkspaceMetricDto {
                        label: metric.label,
                        value: metric.value,
                        tone: metric.tone,
                    })
                    .collect(),
            })
            .collect(),
        features: view
            .features
            .into_iter()
            .map(|feature| FeatureSummaryDto {
                code: feature.code,
                title: feature.title,
                bounded_context: feature.bounded_context,
                area_key: feature.area_key,
                status: feature.status,
                document_path: feature.document_path,
            })
            .collect(),
    }
}

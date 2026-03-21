export interface FeatureSummary {
  readonly code: string;
  readonly title: string;
  readonly boundedContext: string;
  readonly areaKey: string;
  readonly status: string;
  readonly documentPath: string;
}

export interface BoundedContextSummary {
  readonly name: string;
  readonly focus: string;
}

export interface WorkspaceMetric {
  readonly label: string;
  readonly value: string;
  readonly tone: 'neutral' | 'success' | 'warning';
}

export interface WorkspaceAreaSummary {
  readonly key: string;
  readonly label: string;
  readonly route: string;
  readonly boundedContext: string;
  readonly maturity: string;
  readonly implementedFeatureCount: number;
  readonly primaryAction: string;
  readonly highlights: readonly string[];
  readonly operationalChecks: readonly string[];
  readonly metrics: readonly WorkspaceMetric[];
}

export interface BootstrapState {
  readonly applicationName: string;
  readonly shellVersion: string;
  readonly tauriAvailable: boolean;
  readonly databaseConfigured: boolean;
  readonly boundedContexts: readonly BoundedContextSummary[];
  readonly workspaceAreas: readonly WorkspaceAreaSummary[];
  readonly features: readonly FeatureSummary[];
}

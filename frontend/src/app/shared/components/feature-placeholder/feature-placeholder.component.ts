import { Component, computed, inject, input, signal } from '@angular/core';

import { BootstrapService } from '../../../core/services/bootstrap.service';
import { BootstrapState } from '../../../core/models/bootstrap-state';

@Component({
  selector: 'app-feature-placeholder',
  templateUrl: './feature-placeholder.component.html',
  styleUrl: './feature-placeholder.component.css',
})
export class FeaturePlaceholderComponent {
  private readonly bootstrapService = inject(BootstrapService);

  readonly title = input.required<string>();
  readonly summary = input.required<string>();
  readonly contextKey = input.required<string>();
  readonly documentations = input<string[]>([]);
  readonly workflows = input<string[]>([]);

  protected readonly state = signal<BootstrapState | null>(null);
  protected readonly loading = signal(true);
  protected readonly workspace = computed(() =>
    this.state()?.workspaceAreas.find((area) => area.key === this.contextKey()) ?? null,
  );
  protected readonly relatedFeatures = computed(
    () => this.state()?.features.filter((feature) => feature.areaKey === this.contextKey()) ?? [],
  );

  constructor() {
    void this.load();
  }

  protected trackFeature(_: number, feature: BootstrapState['features'][number]): string {
    return `${feature.code}-${feature.title}`;
  }

  private async load(): Promise<void> {
    this.loading.set(true);
    this.state.set(await this.bootstrapService.load());
    this.loading.set(false);
  }
}

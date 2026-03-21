import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { OccupancySummaryRecord } from '../../models/occupancy-record';
import { OccupancyDesktopService } from '../../services/occupancy-desktop.service';

@Component({
  selector: 'app-occupancy-page',
  imports: [ReactiveFormsModule],
  templateUrl: './occupancy-page.component.html',
  styleUrl: './occupancy-page.component.css',
})
export class OccupancyPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly occupancyDesktopService = inject(OccupancyDesktopService);

  protected readonly filtersOpen = signal(false);
  protected readonly summary = signal<OccupancySummaryRecord | null>(null);
  protected readonly errorMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    startDate: this.formBuilder.nonNullable.control(this.todayIso()),
    endDate: this.formBuilder.nonNullable.control(this.todayIso()),
    openHoursPerDay: this.formBuilder.nonNullable.control(12),
  });

  protected readonly occupancyItems = computed(() => this.summary()?.items ?? []);

  constructor() {
    void this.load();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected async load(): Promise<void> {
    this.errorMessage.set('');
    try {
      this.summary.set(await this.occupancyDesktopService.search(this.filtersForm.getRawValue()));
    } catch (error) {
      this.summary.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected hoursLabel(value: number): string {
    return `${value.toFixed(2)} h`;
  }

  protected percentLabel(value: number): string {
    return `${value.toFixed(2)} %`;
  }

  private todayIso(): string {
    return new Date().toISOString().slice(0, 10);
  }
}

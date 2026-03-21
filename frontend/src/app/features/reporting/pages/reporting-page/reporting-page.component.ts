import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { ReportingCustomerDetailRecord, ReportingCustomerRecord } from '../../models/reporting-record';
import { ReportingDesktopService } from '../../services/reporting-desktop.service';

@Component({
  selector: 'app-reporting-page',
  imports: [ReactiveFormsModule],
  templateUrl: './reporting-page.component.html',
  styleUrl: './reporting-page.component.css',
})
export class ReportingPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly reportingDesktopService = inject(ReportingDesktopService);

  protected readonly customers = signal<readonly ReportingCustomerRecord[]>([]);
  protected readonly detail = signal<ReportingCustomerDetailRecord | null>(null);
  protected readonly filtersOpen = signal(false);
  protected readonly errorMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    startDate: this.formBuilder.nonNullable.control(''),
    endDate: this.formBuilder.nonNullable.control(''),
    term: this.formBuilder.nonNullable.control(''),
  });

  protected readonly totalCollected = computed(() =>
    this.customers().reduce((sum, item) => sum + item.collectedTotalCents, 0),
  );

  constructor() {
    void this.load();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected async load(): Promise<void> {
    this.errorMessage.set('');
    try {
      this.customers.set(await this.reportingDesktopService.search(this.filtersForm.getRawValue()));
    } catch (error) {
      this.customers.set([]);
      this.detail.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async openDetail(customerId: number): Promise<void> {
    const filters = this.filtersForm.getRawValue();
    this.errorMessage.set('');
    try {
      this.detail.set(
        await this.reportingDesktopService.getDetails(customerId, filters.startDate, filters.endDate),
      );
    } catch (error) {
      this.detail.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} €`;
  }
}

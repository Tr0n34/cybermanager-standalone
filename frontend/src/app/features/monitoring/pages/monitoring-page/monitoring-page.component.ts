import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { MonitoringCustomerDetailRecord, MonitoringCustomerRecord } from '../../models/monitoring-record';
import { MonitoringDesktopService } from '../../services/monitoring-desktop.service';

@Component({
  selector: 'app-monitoring-page',
  imports: [ReactiveFormsModule],
  templateUrl: './monitoring-page.component.html',
  styleUrl: './monitoring-page.component.css',
})
export class MonitoringPageComponent {
  private static readonly finishedSessionsPageSize = 10;

  private readonly formBuilder = inject(FormBuilder);
  private readonly monitoringDesktopService = inject(MonitoringDesktopService);

  protected readonly customers = signal<readonly MonitoringCustomerRecord[]>([]);
  protected readonly detail = signal<MonitoringCustomerDetailRecord | null>(null);
  protected readonly showFinishedSessions = signal(false);
  protected readonly selectedCustomerName = signal('');
  protected readonly selectedCustomerId = signal<number | null>(null);
  protected readonly filtersOpen = signal(true);
  protected readonly errorMessage = signal('');
  protected readonly finishedSessionsLimit = signal(MonitoringPageComponent.finishedSessionsPageSize);

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    startDate: this.formBuilder.nonNullable.control(this.currentIsoDate()),
    endDate: this.formBuilder.nonNullable.control(this.nextIsoDate()),
  });

  protected readonly totalCollected = computed(() =>
    this.customers().reduce((sum, item) => sum + item.collectedTotalCents, 0),
  );

  protected readonly totalDebt = computed(() =>
    this.customers().reduce((sum, item) => sum + item.debtTotalCents, 0),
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
      this.customers.set(await this.monitoringDesktopService.search(this.filtersForm.getRawValue()));

      const selectedCustomerId = this.selectedCustomerId();
      if (selectedCustomerId !== null) {
        const selectedCustomer = this.customers().find((customer) => customer.id === selectedCustomerId);
        if (selectedCustomer) {
          await this.loadDetail(selectedCustomerId, selectedCustomer.name);
        } else {
          this.selectedCustomerId.set(null);
          this.selectedCustomerName.set('');
          this.showFinishedSessions.set(false);
          this.detail.set(null);
        }
      }
    } catch (error) {
      this.customers.set([]);
      this.detail.set(null);
      this.selectedCustomerId.set(null);
      this.selectedCustomerName.set('');
      this.showFinishedSessions.set(false);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async toggleDetail(customer: MonitoringCustomerRecord): Promise<void> {
    if (this.selectedCustomerId() === customer.id) {
      this.selectedCustomerId.set(null);
      this.selectedCustomerName.set('');
      this.showFinishedSessions.set(false);
      this.detail.set(null);
      return;
    }

    this.selectedCustomerId.set(customer.id);
    this.selectedCustomerName.set(customer.name);
    await this.loadDetail(customer.id, customer.name);
  }

  protected isSelected(customerId: number): boolean {
    return this.selectedCustomerId() === customerId;
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} €`;
  }

  protected toggleFinishedSessions(): void {
    this.showFinishedSessions.update((value) => !value);
  }

  protected loadMoreFinishedSessions(): void {
    this.finishedSessionsLimit.update((value) => value + MonitoringPageComponent.finishedSessionsPageSize);
  }

  protected activeSessions(): MonitoringCustomerDetailRecord['sessions'] {
    return (this.detail()?.sessions ?? []).filter((session) => !this.isFinishedSession(session));
  }

  protected finishedSessions(): MonitoringCustomerDetailRecord['sessions'] {
    return (this.detail()?.sessions ?? []).filter((session) => this.isFinishedSession(session));
  }

  protected visibleFinishedSessions(): MonitoringCustomerDetailRecord['sessions'] {
    return this.finishedSessions().slice(0, this.finishedSessionsLimit());
  }

  protected hasMoreFinishedSessions(): boolean {
    return this.finishedSessions().length > this.visibleFinishedSessions().length;
  }

  protected sessionTitle(session: MonitoringCustomerDetailRecord['sessions'][number]): string {
    if (!this.isFinishedSession(session)) {
      return session.label;
    }

    const source = session.startedAt.trim() || session.stoppedAt.trim();
    if (!source) {
      return 'Session du jour';
    }

    const dateLabel = source.includes(' ') ? source.split(' ')[0] : source;
    return `Session du ${dateLabel}`;
  }

  private async loadDetail(customerId: number, customerName: string): Promise<void> {
    this.errorMessage.set('');
    try {
      const filters = this.filtersForm.getRawValue();
      this.showFinishedSessions.set(false);
      this.finishedSessionsLimit.set(MonitoringPageComponent.finishedSessionsPageSize);
      this.detail.set(
        await this.monitoringDesktopService.getDetails(customerId, customerName, filters.startDate, filters.endDate),
      );
    } catch (error) {
      this.detail.set(null);
      this.showFinishedSessions.set(false);
      this.finishedSessionsLimit.set(MonitoringPageComponent.finishedSessionsPageSize);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  private currentIsoDate(): string {
    return new Date().toISOString().slice(0, 10);
  }

  private nextIsoDate(): string {
    const date = new Date();
    date.setDate(date.getDate() + 1);
    return date.toISOString().slice(0, 10);
  }

  private isFinishedSession(session: MonitoringCustomerDetailRecord['sessions'][number]): boolean {
    return session.stoppedAt.trim().length > 0 || session.label.toLowerCase().includes('terminee');
  }
}

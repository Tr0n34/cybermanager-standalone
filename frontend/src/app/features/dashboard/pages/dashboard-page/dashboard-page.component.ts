import { Component, computed, signal } from '@angular/core';
import {
  MonitoringCustomerDetailRecord,
  MonitoringCustomerRecord,
} from '../../../monitoring/models/monitoring-record';
import { MonitoringDesktopService } from '../../../monitoring/services/monitoring-desktop.service';

@Component({
  selector: 'app-dashboard-page',
  templateUrl: './dashboard-page.component.html',
  styleUrl: './dashboard-page.component.css',
})
export class DashboardPageComponent {
  protected readonly loading = signal(true);
  protected readonly monitoringRows = signal<readonly MonitoringCustomerRecord[]>([]);
  protected readonly monitoringDetail = signal<MonitoringCustomerDetailRecord | null>(null);
  protected readonly selectedMonitoringId = signal<number | null>(null);
  protected readonly totalCollected = computed(() =>
    this.monitoringRows().reduce((sum, item) => sum + item.collectedTotalCents, 0),
  );
  protected readonly totalDebt = computed(() =>
    this.monitoringRows().reduce((sum, item) => sum + item.debtTotalCents, 0),
  );

  constructor(private readonly monitoringDesktopService: MonitoringDesktopService) {
    void this.load();
  }

  protected async toggleMonitoringDetail(customer: MonitoringCustomerRecord): Promise<void> {
    if (this.selectedMonitoringId() === customer.id) {
      this.selectedMonitoringId.set(null);
      this.monitoringDetail.set(null);
      return;
    }

    this.selectedMonitoringId.set(customer.id);
    this.monitoringDetail.set(await this.monitoringDesktopService.getDetails(customer.id, customer.name));
  }

  protected isMonitoringDetailOpen(customerId: number): boolean {
    return this.selectedMonitoringId() === customerId;
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} €`;
  }

  protected durationLabel(minutes: number): string {
    const hours = Math.floor(minutes / 60);
    const remainingMinutes = minutes % 60;
    return `${`${hours}`.padStart(2, '0')}:${`${remainingMinutes}`.padStart(2, '0')}`;
  }

  protected remainingCreditLabel(customer: MonitoringCustomerRecord): string {
    if (customer.remainingMinutes <= 0 && customer.customerType !== 'SUBSCRIBER') {
      return '-';
    }

    return `${this.durationLabel(customer.remainingMinutes)} · ${customer.remainingMinutes} min`;
  }

  protected customerTypeLabel(value: string): string {
    return value === 'SUBSCRIBER' ? 'Abonne' : 'Client journalier';
  }

  protected amountDue(customer: MonitoringCustomerRecord): number {
    return customer.purchasesTotalCents + customer.debtTotalCents;
  }

  private async load(): Promise<void> {
    this.loading.set(true);
    try {
      this.monitoringRows.set(await this.monitoringDesktopService.search({}));
    } finally {
      this.loading.set(false);
    }
  }
}

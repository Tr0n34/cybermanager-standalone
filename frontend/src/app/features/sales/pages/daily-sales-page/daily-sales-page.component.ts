import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { SaleRecord } from '../../models/sales-record';
import { SalesDesktopService } from '../../services/sales-desktop.service';

@Component({
  selector: 'app-daily-sales-page',
  imports: [ReactiveFormsModule],
  templateUrl: './daily-sales-page.component.html',
  styleUrl: './daily-sales-page.component.css',
})
export class DailySalesPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly salesDesktopService = inject(SalesDesktopService);

  protected readonly sales = signal<readonly SaleRecord[]>([]);
  protected readonly filtersOpen = signal(false);

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
  });

  protected readonly visibleSales = computed(() => {
    const term = this.filtersForm.controls.term.getRawValue().trim().toLowerCase();
    return this.sales().filter(
      (sale) =>
        term.length === 0 ||
        sale.customerName.toLowerCase().includes(term) ||
        sale.label.toLowerCase().includes(term),
    );
  });

  constructor() {
    void this.load();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected async load(): Promise<void> {
    this.sales.set(await this.salesDesktopService.searchSales({ date: '2026-03-16' }));
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} €`;
  }
}

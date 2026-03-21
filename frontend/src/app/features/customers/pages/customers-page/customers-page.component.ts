import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { SubscriptionOfferRecord } from '../../../subscriptions/models/subscription-offer-record';
import { SubscriptionsDesktopService } from '../../../subscriptions/services/subscriptions-desktop.service';
import { CustomerDetailsRecord, CustomerRecord, TransportError } from '../../models/customer-record';
import { CustomersDesktopService } from '../../services/customers-desktop.service';

@Component({
  selector: 'app-customers-page',
  imports: [ReactiveFormsModule],
  templateUrl: './customers-page.component.html',
  styleUrl: './customers-page.component.css',
})
export class CustomersPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly customersDesktopService = inject(CustomersDesktopService);
  private readonly subscriptionsDesktopService = inject(SubscriptionsDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly panelOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly selectedCustomerId = signal<number | null>(null);
  protected readonly customers = signal<readonly CustomerRecord[]>([]);
  protected readonly offers = signal<readonly SubscriptionOfferRecord[]>([]);
  protected readonly selectedCustomerDetails = signal<CustomerDetailsRecord | null>(null);
  protected readonly currentPage = signal(1);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');
  private customerSearchRequestId = 0;

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    customerType: this.formBuilder.nonNullable.control('' as '' | 'WALK_IN' | 'SUBSCRIBER'),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    fullName: this.formBuilder.nonNullable.control(''),
    email: this.formBuilder.control(''),
    phone: this.formBuilder.control(''),
    customerType: this.formBuilder.nonNullable.control('WALK_IN' as 'WALK_IN' | 'SUBSCRIBER'),
    subscriptionOfferId: this.formBuilder.control(''),
  });

  constructor() {
    void this.initializePage();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    this.currentPage.set(1);
    void this.loadCustomers();
  }

  protected onCustomerTypeChanged(): void {
    if (this.editorForm.getRawValue().customerType === 'WALK_IN') {
      this.editorForm.patchValue({ subscriptionOfferId: '' });
    }
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedCustomerId.set(null);
    this.selectedCustomerDetails.set(null);
    this.panelOpen.set(false);
    this.createModalOpen.set(true);
    this.editorForm.setValue({
      id: null,
      fullName: '',
      email: '',
      phone: '',
      customerType: 'WALK_IN',
      subscriptionOfferId: '',
    });
  }

  protected async openEdition(customerId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const customer = await this.customersDesktopService.getDetails(customerId);
      this.selectedCustomerId.set(customer.id);
      this.selectedCustomerDetails.set(customer);
      this.panelOpen.set(true);
      this.editorForm.setValue({
        id: customer.id,
        fullName: customer.fullName,
        email: customer.email ?? '',
        phone: customer.phone ?? '',
        customerType: customer.customerType,
        subscriptionOfferId: '',
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closePanel(): void {
    this.panelOpen.set(false);
    this.selectedCustomerId.set(null);
    this.selectedCustomerDetails.set(null);
    this.errorMessage.set('');
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.selectedCustomerId.set(null);
    this.selectedCustomerDetails.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (value.id) {
        const details = await this.customersDesktopService.update({
          id: value.id,
          fullName: value.fullName,
          email: this.normalizeOptionalText(value.email),
          phone: this.normalizeOptionalText(value.phone),
          customerType: value.customerType,
          subscriptionOfferId: this.parseSubscriptionOfferId(value.subscriptionOfferId),
        });
        this.selectedCustomerId.set(details.id);
        this.selectedCustomerDetails.set(details);
        this.successMessage.set('Client mis a jour.');
      } else {
        await this.customersDesktopService.create({
          fullName: value.fullName,
          email: this.normalizeOptionalText(value.email),
          phone: this.normalizeOptionalText(value.phone),
          customerType: value.customerType,
          subscriptionOfferId: this.parseSubscriptionOfferId(value.subscriptionOfferId),
        });
        this.successMessage.set('Client cree.');
        this.revealCreatedCustomer();
      }

      await this.loadCustomers();
      if (!value.id) {
        this.closeCreateModal();
      }
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.saving.set(false);
    }
  }

  protected previousPage(): void {
    if (this.currentPage() > 1) {
      this.currentPage.update((value) => value - 1);
    }
  }

  protected nextPage(): void {
    if (this.currentPage() < this.totalPages()) {
      this.currentPage.update((value) => value + 1);
    }
  }

  protected visibleCustomers(): readonly CustomerRecord[] {
    const start = (this.currentPage() - 1) * this.pageSize();
    return this.customers().slice(start, start + this.pageSize());
  }

  protected totalPages(): number {
    return Math.max(1, Math.ceil(this.customers().length / this.pageSize()));
  }

  protected hasMultiplePages(): boolean {
    return this.totalPages() > 1;
  }

  protected selectedOfferRequired(): boolean {
    return this.editorForm.getRawValue().customerType === 'SUBSCRIBER';
  }

  protected customerTypeLabel(customerType: CustomerRecord['customerType']): string {
    return customerType === 'SUBSCRIBER' ? 'Abonne' : 'Client';
  }

  protected customerStatusLabel(status: CustomerRecord['status']): string {
    return status === 'ACTIVE' ? 'Actif' : 'Archive';
  }

  protected remainingMinutesLabel(minutes: number): string {
    return minutes > 0 ? `${minutes} min` : 'Aucun credit';
  }

  protected moneyLabel(amountCents: number): string {
    return `${(amountCents / 100).toFixed(2)} €`;
  }

  protected contactLabel(value: string | null | undefined, fallback: string): string {
    const normalized = value?.trim();
    return normalized?.length ? normalized : fallback;
  }

  private async initializePage(): Promise<void> {
    this.loading.set(true);

    try {
      const [offers] = await Promise.all([
        this.subscriptionsDesktopService.search({ status: 'ACTIVE' }),
        this.loadCustomers(),
      ]);
      this.offers.set(offers);
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
      this.loading.set(false);
    }
  }

  private async loadCustomers(): Promise<void> {
    this.loading.set(true);
    const requestId = ++this.customerSearchRequestId;

    try {
      const value = this.filtersForm.getRawValue();
      const customers = await this.customersDesktopService.search({
        term: value.term,
        customerType: value.customerType,
      });
      if (requestId !== this.customerSearchRequestId) {
        return;
      }
      this.customers.set(customers);
      this.currentPage.set(Math.min(this.currentPage(), Math.max(1, this.totalPages())));
      const selectedCustomerId = this.selectedCustomerId();
      if (selectedCustomerId !== null && !customers.some((customer) => customer.id === selectedCustomerId)) {
        this.closePanel();
      }
    } catch (error) {
      if (requestId !== this.customerSearchRequestId) {
        return;
      }
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      if (requestId === this.customerSearchRequestId) {
        this.loading.set(false);
      }
    }
  }

  private pageSize(): number {
    return Number(this.filtersForm.getRawValue().pageSize || 10);
  }

  private parseSubscriptionOfferId(value: string | null): number | null {
    if (!value) {
      return null;
    }

    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : null;
  }

  private normalizeOptionalText(value: string | null): string | null {
    const normalized = value?.trim() ?? '';
    return normalized.length > 0 ? normalized : null;
  }

  private readErrorMessage(error: unknown): string {
    if (typeof error === 'object' && error && 'message' in error) {
      return (error as TransportError).message;
    }

    return 'Une erreur technique est survenue.';
  }

  private revealCreatedCustomer(): void {
    this.currentPage.set(1);
    this.filtersForm.patchValue({
      term: '',
      customerType: '',
    });
  }
}

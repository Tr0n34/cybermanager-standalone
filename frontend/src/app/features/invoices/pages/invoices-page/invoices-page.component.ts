import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { CompanyProfile } from '../../../company/models/company-profile';
import { CompanyDesktopService } from '../../../company/services/company-desktop.service';
import { CustomerDetailsRecord, CustomerRecord } from '../../../customers/models/customer-record';
import { CustomersDesktopService } from '../../../customers/services/customers-desktop.service';
import { ProductRecord } from '../../../products/models/product-record';
import { ProductsDesktopService } from '../../../products/services/products-desktop.service';
import {
  InvoiceDetailRecord,
  InvoiceDraftLineRecord,
  InvoiceIssuerRecord,
  InvoiceRecipientRecord,
  InvoiceSummaryPageRecord,
  InvoiceSummaryRecord,
} from '../../models/invoice-record';
import { InvoicesDesktopService } from '../../services/invoices-desktop.service';

@Component({
  selector: 'app-invoices-page',
  imports: [ReactiveFormsModule],
  templateUrl: './invoices-page.component.html',
  styleUrl: './invoices-page.component.css',
})
export class InvoicesPageComponent {
  private static readonly EURO_TO_CENTS = 100;
  private readonly formBuilder = inject(FormBuilder);
  private readonly invoicesDesktopService = inject(InvoicesDesktopService);
  private readonly customersDesktopService = inject(CustomersDesktopService);
  private readonly productsDesktopService = inject(ProductsDesktopService);
  private readonly companyDesktopService = inject(CompanyDesktopService);

  protected readonly filtersOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly creating = signal(false);
  protected readonly invoices = signal<readonly InvoiceSummaryRecord[]>([]);
  protected readonly totalInvoicesCount = signal(0);
  protected readonly currentPage = signal(1);
  protected readonly selectedInvoice = signal<InvoiceDetailRecord | null>(null);
  protected readonly infoMessage = signal('');
  protected readonly errorMessage = signal('');
  protected readonly customerSuggestions = signal<readonly CustomerRecord[]>([]);
  protected readonly customerSuggestionsOpen = signal(false);
  protected readonly selectedCustomerName = signal<string | null>(null);
  protected readonly selectedCustomerDetails = signal<CustomerDetailsRecord | null>(null);
  protected readonly availableProducts = signal<readonly ProductRecord[]>([]);
  protected readonly companyProfile = signal<CompanyProfile | null>(null);
  protected readonly draftLines = signal<readonly InvoiceDraftLineRecord[]>([]);
  protected readonly nextDraftLineId = signal(1);
  private customerSuggestionRequestId = 0;

  protected readonly filtersForm = this.formBuilder.group({
    number: this.formBuilder.nonNullable.control(''),
    customer: this.formBuilder.nonNullable.control(''),
    startDate: this.formBuilder.nonNullable.control(''),
    endDate: this.formBuilder.nonNullable.control(''),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly createForm = this.formBuilder.group({
    existingCustomerQuery: this.formBuilder.nonNullable.control(''),
    issuerLegalName: this.formBuilder.nonNullable.control(''),
    issuerRegistrationNumber: this.formBuilder.nonNullable.control(''),
    issuerTaxIdentifier: this.formBuilder.nonNullable.control(''),
    issuerAddress: this.formBuilder.nonNullable.control(''),
    issuerPhone: this.formBuilder.nonNullable.control(''),
    issuerEmail: this.formBuilder.nonNullable.control(''),
    recipientName: this.formBuilder.nonNullable.control(''),
    recipientEmail: this.formBuilder.nonNullable.control(''),
    recipientAddress: this.formBuilder.nonNullable.control(''),
  });

  protected readonly totalInvoices = computed(() => this.totalInvoicesCount());
  protected readonly hasSelectedInvoice = computed(() => this.selectedInvoice() !== null);
  protected readonly totalPages = computed(() =>
    Math.max(1, Math.ceil(this.totalInvoicesCount() / this.pageSize())),
  );
  protected readonly hasMultiplePages = computed(() => this.totalPages() > 1);
  protected readonly draftTotalHtCents = computed(() =>
    this.draftLines().reduce(
      (sum, line) => sum + Math.max(line.unitPriceHtCents, 0) * Math.max(line.quantity || 0, 0),
      0,
    ),
  );
  protected readonly draftTotalVatCents = computed(() =>
    this.draftLines().reduce((sum, line) => sum + Math.max(line.vatCents, 0), 0),
  );
  protected readonly draftTotalCents = computed(() =>
    this.draftTotalHtCents() + this.draftTotalVatCents(),
  );
  protected readonly selectedCustomerRecentPurchases = computed(() => {
    const customerDetails = this.selectedCustomerDetails();
    if (!customerDetails) {
      return [];
    }

    const latestOccurredAt = customerDetails.purchaseHistory[0]?.occurredAt ?? null;
    if (!latestOccurredAt) {
      return [];
    }

    return customerDetails.purchaseHistory.filter((purchase) => purchase.occurredAt === latestOccurredAt);
  });

  constructor() {
    void this.load();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected async resetAndLoad(): Promise<void> {
    this.currentPage.set(1);
    await this.load();
  }

  protected async openCreateModal(): Promise<void> {
    this.errorMessage.set('');
    this.infoMessage.set('');
    this.selectedCustomerName.set(null);
    this.selectedCustomerDetails.set(null);
    this.customerSuggestions.set([]);
    this.customerSuggestionsOpen.set(false);
    await this.loadInvoiceFormDependencies();
    this.resetDraftLines();
    const company = this.companyProfile();
    this.createForm.setValue({
      existingCustomerQuery: '',
      issuerLegalName: company?.legalName ?? '',
      issuerRegistrationNumber: company?.registrationNumber ?? '',
      issuerTaxIdentifier: company?.taxIdentifier ?? '',
      issuerAddress: company?.address ?? '',
      issuerPhone: company?.phone ?? '',
      issuerEmail: company?.email ?? '',
      recipientName: '',
      recipientEmail: '',
      recipientAddress: '',
    });
    this.createModalOpen.set(true);
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.customerSuggestionsOpen.set(false);
    this.selectedCustomerName.set(null);
    this.selectedCustomerDetails.set(null);
  }

  protected async load(): Promise<void> {
    this.errorMessage.set('');
    try {
      const result = await this.invoicesDesktopService.search({
        ...this.filtersForm.getRawValue(),
        page: this.currentPage(),
        pageSize: this.pageSize(),
      });
      this.applyInvoiceSearchResult(result);

      const selectedInvoiceId = this.selectedInvoice()?.id ?? null;
      if (selectedInvoiceId !== null && !this.invoices().some((invoice) => invoice.id === selectedInvoiceId)) {
        this.selectedInvoice.set(null);
      }
    } catch (error) {
      this.invoices.set([]);
      this.totalInvoicesCount.set(0);
      this.selectedInvoice.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async select(id: number): Promise<void> {
    this.errorMessage.set('');
    try {
      this.selectedInvoice.set(await this.invoicesDesktopService.getDetails(id));
    } catch (error) {
      this.selectedInvoice.set(null);
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async createManual(): Promise<void> {
    const recipient = this.resolveInvoiceRecipient();
    const issuer = this.resolveInvoiceIssuer();
    const customerName = recipient.name;
    const lines = this.draftLines()
      .map((line) => ({
        ...line,
        label: line.label.trim(),
        quantity: Math.max(Number(line.quantity) || 0, 0),
        unitPriceHtCents: Math.max(Number(line.unitPriceHtCents) || 0, 0),
        vatCents: Math.max(Number(line.vatCents) || 0, 0),
      }))
      .filter((line) => line.productId !== null);

    this.errorMessage.set('');
    this.infoMessage.set('');
    this.creating.set(true);

    try {
      if (!customerName) {
        this.errorMessage.set('Renseignez le destinataire de la facture.');
        return;
      }
      if (!issuer.legalName) {
        this.errorMessage.set("Renseignez l'emetteur de la facture.");
        return;
      }
      if (!lines.length) {
        this.errorMessage.set('Ajoutez au moins une ligne de facture.');
        return;
      }
      if (lines.some((line) => line.productId === null || !line.label)) {
        this.errorMessage.set('Chaque ligne de facture doit etre rattachee a un produit.');
        return;
      }

      this.selectedInvoice.set(await this.invoicesDesktopService.createManual(customerName, issuer, recipient, lines));
      await this.load();
      this.infoMessage.set('Facture manuelle creee.');
      this.closeCreateModal();
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    } finally {
      this.creating.set(false);
    }
  }

  protected async cancelSelected(): Promise<void> {
    if (!this.selectedInvoice()) {
      return;
    }
    this.errorMessage.set('');
    try {
      this.selectedInvoice.set(await this.invoicesDesktopService.cancel(this.selectedInvoice()!.id));
      await this.load();
      this.infoMessage.set('Facture annulee.');
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async reissueSelected(): Promise<void> {
    if (!this.selectedInvoice()) {
      return;
    }
    this.errorMessage.set('');
    try {
      const result = await this.invoicesDesktopService.reissuePdf(this.selectedInvoice()!.id);
      this.infoMessage.set(`PDF ouvert: ${result}`);
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected async deleteInvoice(id: number): Promise<void> {
    this.errorMessage.set('');
    this.infoMessage.set('');
    try {
      await this.invoicesDesktopService.delete(id);
      if (this.selectedInvoice()?.id === id) {
        this.selectedInvoice.set(null);
      }
      if (this.invoices().length === 1 && this.currentPage() > 1) {
        this.currentPage.update((value) => value - 1);
      }
      await this.load();
      this.infoMessage.set('Facture supprimee definitivement.');
    } catch (error) {
      this.errorMessage.set(readTransportErrorMessage(error));
    }
  }

  protected money(amountCents: number): string {
    return `${(amountCents / 100).toFixed(2)} EUR`;
  }

  protected async previousPage(): Promise<void> {
    if (this.currentPage() <= 1) {
      return;
    }
    this.currentPage.update((value) => value - 1);
    await this.load();
  }

  protected async nextPage(): Promise<void> {
    if (this.currentPage() >= this.totalPages()) {
      return;
    }
    this.currentPage.update((value) => value + 1);
    await this.load();
  }

  protected centsToEuroAmount(amountCents: number): string {
    return (Math.max(amountCents, 0) / InvoicesPageComponent.EURO_TO_CENTS).toFixed(2);
  }

  protected lineTotalCents(line: InvoiceDraftLineRecord): number {
    return Math.max(line.unitPriceHtCents, 0) * Math.max(line.quantity || 0, 0) + Math.max(line.vatCents, 0);
  }

  protected async onCustomerQueryChanged(): Promise<void> {
    const query = this.createForm.controls.existingCustomerQuery.getRawValue().trim();
    this.selectedCustomerName.set(null);
    this.selectedCustomerDetails.set(null);
    this.resetDraftLines();
    this.createForm.patchValue(
      {
        recipientName: query,
      },
      { emitEvent: false },
    );
    await this.loadCustomerSuggestions(query);
  }

  protected onRecipientNameChanged(value: string): void {
    const selectedCustomerName = this.selectedCustomerName();
    if (!selectedCustomerName) {
      return;
    }

    if (value.trim().toLowerCase() === selectedCustomerName.trim().toLowerCase()) {
      return;
    }

    this.selectedCustomerName.set(null);
    this.selectedCustomerDetails.set(null);
    this.customerSuggestions.set([]);
    this.customerSuggestionsOpen.set(false);
    this.createForm.patchValue({ existingCustomerQuery: '' }, { emitEvent: false });
    this.resetDraftLines();
  }

  protected async openCustomerSuggestions(): Promise<void> {
    await this.loadCustomerSuggestions(this.createForm.controls.existingCustomerQuery.getRawValue().trim());
  }

  protected async selectSuggestedCustomer(customer: CustomerRecord): Promise<void> {
    this.selectedCustomerName.set(customer.fullName);
    this.createForm.patchValue({
      existingCustomerQuery: customer.fullName,
      recipientName: customer.fullName,
    });
    this.customerSuggestionsOpen.set(false);
    await this.loadSelectedCustomerDetails(customer.id);
  }

  protected addDraftLine(): void {
    this.draftLines.update((lines) => [...lines, this.createEmptyDraftLine()]);
    this.nextDraftLineId.update((value) => value + 1);
  }

  protected removeDraftLine(lineId: number): void {
    this.draftLines.update((lines) => {
      const remaining = lines.filter((line) => line.id !== lineId);
      return remaining.length > 0 ? remaining : [this.createEmptyDraftLine()];
    });
  }

  protected updateDraftLineQuantity(lineId: number, quantity: number): void {
    this.draftLines.update((lines) =>
      lines.map((line) => (line.id === lineId ? { ...line, quantity: Math.max(quantity || 0, 0) } : line)),
    );
  }

  protected updateDraftLineUnitPriceHt(lineId: number, unitPriceHtEuros: number): void {
    const unitPriceHtCents = this.euroAmountToCents(unitPriceHtEuros);
    this.draftLines.update((lines) =>
      lines.map((line) =>
        line.id === lineId ? { ...line, unitPriceHtCents: Math.max(unitPriceHtCents || 0, 0) } : line,
      ),
    );
  }

  protected updateDraftLineVat(lineId: number, vatEuros: number): void {
    const vatCents = this.euroAmountToCents(vatEuros);
    this.draftLines.update((lines) =>
      lines.map((line) => (line.id === lineId ? { ...line, vatCents: Math.max(vatCents || 0, 0) } : line)),
    );
  }

  protected updateDraftLineProduct(lineId: number, productId: number): void {
    const product = this.availableProducts().find((entry) => entry.id === productId) ?? null;
    this.draftLines.update((lines) =>
      lines.map((line) => {
        if (line.id !== lineId) {
          return line;
        }

        if (!product) {
          return { ...line, productId: null, label: '', unitPriceHtCents: 0, vatCents: 0 };
        }

        const quantity = Math.max(line.quantity || 1, 1);
        const totalHt = product.priceCents * quantity;
        const vatCents = Math.round(totalHt * 0.2);
        return {
          ...line,
          productId: product.id,
          label: product.name,
          quantity,
          unitPriceHtCents: product.priceCents,
          vatCents,
        };
      }),
    );
  }

  private async loadCustomerSuggestions(term: string): Promise<void> {
    const normalizedTerm = term.trim().toLowerCase();
    if (!normalizedTerm) {
      this.customerSuggestionRequestId += 1;
      this.customerSuggestions.set([]);
      this.customerSuggestionsOpen.set(false);
      return;
    }

    const requestId = ++this.customerSuggestionRequestId;
    this.customerSuggestionsOpen.set(true);
    try {
      const suggestions = await this.customersDesktopService.search({
        term: normalizedTerm,
        customerType: 'SUBSCRIBER',
      });
      if (requestId !== this.customerSuggestionRequestId) {
        return;
      }
      const limitedSuggestions = suggestions.slice(0, 8);
      this.customerSuggestions.set(limitedSuggestions);
      this.customerSuggestionsOpen.set(true);
    } catch {
      if (requestId === this.customerSuggestionRequestId) {
        this.customerSuggestions.set([]);
        this.customerSuggestionsOpen.set(false);
      }
    }
  }

  private resolveInvoiceIssuer(): InvoiceIssuerRecord {
    const form = this.createForm.getRawValue();
    return {
      legalName: form.issuerLegalName.trim(),
      registrationNumber: form.issuerRegistrationNumber.trim(),
      taxIdentifier: form.issuerTaxIdentifier.trim(),
      address: form.issuerAddress.trim(),
      phone: form.issuerPhone.trim(),
      email: form.issuerEmail.trim(),
    };
  }

  private resolveInvoiceRecipient(): InvoiceRecipientRecord {
    const form = this.createForm.getRawValue();
    return {
      name: form.recipientName.trim() || this.selectedCustomerName() || '',
      email: form.recipientEmail.trim(),
      address: form.recipientAddress.trim(),
    };
  }

  private async loadSelectedCustomerDetails(customerId: number): Promise<void> {
    try {
      const customerDetails = await this.customersDesktopService.getDetails(customerId);
      this.selectedCustomerDetails.set(customerDetails);
      this.createForm.patchValue({
        recipientName: customerDetails.fullName,
      });
      if (customerDetails.customerType === 'SUBSCRIBER') {
        this.prefillDraftLinesFromLatestPurchases(customerDetails);
      } else {
        this.resetDraftLines();
      }
    } catch {
      this.selectedCustomerDetails.set(null);
      this.resetDraftLines();
    }
  }

  private createEmptyDraftLine(): InvoiceDraftLineRecord {
    return {
      id: this.nextDraftLineId(),
      productId: null,
      label: '',
      quantity: 1,
      unitPriceHtCents: 0,
      vatCents: 0,
    };
  }

  private resetDraftLines(): void {
    this.nextDraftLineId.set(1);
    this.draftLines.set([this.createEmptyDraftLine()]);
    this.nextDraftLineId.set(2);
  }

  private prefillDraftLinesFromLatestPurchases(customerDetails: CustomerDetailsRecord): void {
    const latestOccurredAt = customerDetails.purchaseHistory[0]?.occurredAt ?? null;
    if (!latestOccurredAt) {
      this.resetDraftLines();
      return;
    }

    const matchingProducts = customerDetails.purchaseHistory
      .filter((purchase) => purchase.occurredAt === latestOccurredAt)
      .map((purchase) => {
        const product = this.findProductByLabel(purchase.label);
        if (!product) {
          return null;
        }

        return {
          productId: product.id,
          label: product.name,
          unitPriceHtCents: product.priceCents,
          vatCents: Math.round(product.priceCents * 0.2),
        };
      })
      .filter((line): line is { productId: number; label: string; unitPriceHtCents: number; vatCents: number } => line !== null);

    if (!matchingProducts.length) {
      this.resetDraftLines();
      return;
    }

    const prefilledLines = matchingProducts.map((line, index) => ({
      id: index + 1,
      productId: line.productId,
      label: line.label,
      quantity: 1,
      unitPriceHtCents: line.unitPriceHtCents,
      vatCents: line.vatCents,
    }));
    this.draftLines.set(prefilledLines);
    this.nextDraftLineId.set(prefilledLines.length + 1);
  }

  private async loadInvoiceFormDependencies(): Promise<void> {
    if (!this.availableProducts().length) {
      try {
        this.availableProducts.set(await this.productsDesktopService.search({ status: 'ACTIVE' }));
      } catch {
        this.availableProducts.set([]);
      }
    }

    if (this.companyProfile() !== null) {
      return;
    }

    try {
      this.companyProfile.set(await this.companyDesktopService.get());
    } catch {
      this.companyProfile.set({
        legalName: '',
        registrationNumber: '',
        taxIdentifier: '',
        address: '',
        phone: '',
        email: '',
      });
    }
  }

  private euroAmountToCents(value: number): number {
    return Math.max(Math.round((Number(value) || 0) * InvoicesPageComponent.EURO_TO_CENTS), 0);
  }

  private findProductByLabel(label: string): ProductRecord | null {
    const normalizedLabel = label.trim().toLowerCase();
    return this.availableProducts().find((product) => product.name.trim().toLowerCase() === normalizedLabel) ?? null;
  }

  private applyInvoiceSearchResult(result: InvoiceSummaryPageRecord): void {
    this.invoices.set(result.items);
    this.totalInvoicesCount.set(result.total);
    this.currentPage.set(result.page);
  }

  private pageSize(): number {
    return Math.max(Number(this.filtersForm.getRawValue().pageSize || 10), 1);
  }
}

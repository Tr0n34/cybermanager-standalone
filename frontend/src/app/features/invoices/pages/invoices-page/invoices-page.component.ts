import { Component, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { readTransportErrorMessage } from '../../../../core/services/transport-error';
import { CompanyProfile } from '../../../company/models/company-profile';
import { CompanyDesktopService } from '../../../company/services/company-desktop.service';
import { CustomerDetailsRecord, CustomerRecord } from '../../../customers/models/customer-record';
import { CustomersDesktopService } from '../../../customers/services/customers-desktop.service';
import { ProductRecord } from '../../../products/models/product-record';
import { ProductsDesktopService } from '../../../products/services/products-desktop.service';
import { PricingRuleRecord } from '../../../sales/models/sales-record';
import { SalesDesktopService } from '../../../sales/services/sales-desktop.service';
import { SubscriptionOfferRecord } from '../../../subscriptions/models/subscription-offer-record';
import { SubscriptionsDesktopService } from '../../../subscriptions/services/subscriptions-desktop.service';
import {
  InvoiceCatalogItemRecord,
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
  private readonly subscriptionsDesktopService = inject(SubscriptionsDesktopService);
  private readonly salesDesktopService = inject(SalesDesktopService);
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
  protected readonly availableSubscriptions = signal<readonly SubscriptionOfferRecord[]>([]);
  protected readonly availablePricingRules = signal<readonly PricingRuleRecord[]>([]);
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
  protected readonly availableCatalogItems = computed<readonly InvoiceCatalogItemRecord[]>(() => [
    ...this.availableProducts().map((product) => ({
      kind: 'PRODUCT' as const,
      id: product.id,
      label: product.name,
      unitPriceHtCents: product.priceCents,
      vatRatePercent: product.vatRatePercent,
    })),
    ...this.availableSubscriptions().map((offer) => ({
      kind: 'SUBSCRIPTION' as const,
      id: offer.id,
      label: offer.name,
      unitPriceHtCents: offer.priceCents,
      vatRatePercent: offer.vatRatePercent,
    })),
    ...this.availablePricingRules().map((rule) => ({
      kind: 'CONNECTION' as const,
      id: rule.id,
      label: this.connectionPricingLabel(rule),
      unitPriceHtCents: rule.priceCents,
      vatRatePercent: rule.vatRatePercent,
    })),
  ]);
  protected readonly draftTotalHtCents = computed(() =>
    this.draftLines().reduce(
      (sum, line) => sum + Math.max(line.unitPriceHtCents, 0) * Math.max(line.quantity || 0, 0),
      0,
    ),
  );
  protected readonly draftTotalVatCents = computed(() =>
    this.draftLines().reduce((sum, line) => sum + this.lineVatCents(line), 0),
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

  protected closeSelectedInvoice(): void {
    this.selectedInvoice.set(null);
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
        vatRatePercent: Math.max(Number(line.vatRatePercent) || 0, 0),
      }))
      .filter((line) => line.sourceId !== null);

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
      if (lines.some((line) => line.sourceId === null || !line.label)) {
        this.errorMessage.set('Chaque ligne de facture doit etre rattachee a un produit, abonnement ou service.');
        return;
      }

      await this.invoicesDesktopService.createManual(customerName, issuer, recipient, lines);
      await this.load();
      this.selectedInvoice.set(null);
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

  protected lineVatCents(line: InvoiceDraftLineRecord): number {
    const totalHt = Math.max(line.unitPriceHtCents, 0) * Math.max(line.quantity || 0, 0);
    return Math.round((totalHt * Math.max(line.vatRatePercent || 0, 0)) / 100);
  }

  protected lineTotalCents(line: InvoiceDraftLineRecord): number {
    return Math.max(line.unitPriceHtCents, 0) * Math.max(line.quantity || 0, 0) + this.lineVatCents(line);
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

  protected updateDraftLineVatRate(lineId: number, vatRatePercent: number): void {
    this.draftLines.update((lines) =>
      lines.map((line) =>
        line.id === lineId
          ? { ...line, vatRatePercent: Math.max(Math.min(vatRatePercent || 0, 100), 0) }
          : line,
      ),
    );
  }

  protected updateDraftLineSource(lineId: number, value: string): void {
    const item = this.findCatalogItemByValue(value);
    this.draftLines.update((lines) =>
      lines.map((line) => {
        if (line.id !== lineId) {
          return line;
        }

        if (!item) {
          return {
            ...line,
            sourceId: null,
            label: '',
            unitPriceHtCents: 0,
            vatRatePercent: 20,
          };
        }

        return {
          ...line,
          sourceKind: item.kind,
          sourceId: item.id,
          label: item.label,
          quantity: Math.max(line.quantity || 1, 1),
          unitPriceHtCents: item.unitPriceHtCents,
          vatRatePercent: item.vatRatePercent,
        };
      }),
    );
  }

  protected catalogValue(line: InvoiceDraftLineRecord): string {
    return line.sourceId === null ? '' : `${line.sourceKind}:${line.sourceId}`;
  }

  protected catalogLabel(item: InvoiceCatalogItemRecord): string {
    const kindLabel =
      item.kind === 'PRODUCT' ? 'Produit' : item.kind === 'SUBSCRIPTION' ? 'Forfait' : 'Service';
    return `${kindLabel} - ${item.label} - ${this.money(item.unitPriceHtCents)} - TVA ${item.vatRatePercent}%`;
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
      sourceKind: 'PRODUCT',
      sourceId: null,
      label: '',
      quantity: 1,
      unitPriceHtCents: 0,
      vatRatePercent: 20,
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

    const matchingItems = customerDetails.purchaseHistory
      .filter((purchase) => purchase.occurredAt === latestOccurredAt)
      .map((purchase) => this.findCatalogItemByLabel(purchase.label))
      .filter((item): item is InvoiceCatalogItemRecord => item !== null);

    if (!matchingItems.length) {
      this.resetDraftLines();
      return;
    }

    const prefilledLines = matchingItems.map((item, index) => ({
      id: index + 1,
      sourceKind: item.kind,
      sourceId: item.id,
      label: item.label,
      quantity: 1,
      unitPriceHtCents: item.unitPriceHtCents,
      vatRatePercent: item.vatRatePercent,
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

    if (!this.availableSubscriptions().length) {
      try {
        this.availableSubscriptions.set(await this.subscriptionsDesktopService.search({ status: 'ACTIVE' }));
      } catch {
        this.availableSubscriptions.set([]);
      }
    }

    if (!this.availablePricingRules().length) {
      try {
        this.availablePricingRules.set(await this.salesDesktopService.getPricing());
      } catch {
        this.availablePricingRules.set([]);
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

  private findCatalogItemByLabel(label: string): InvoiceCatalogItemRecord | null {
    const normalizedLabel = label.trim().toLowerCase();
    return (
      this.availableCatalogItems().find((item) => item.label.trim().toLowerCase() === normalizedLabel) ?? null
    );
  }

  private findCatalogItemByValue(value: string): InvoiceCatalogItemRecord | null {
    const [kind, rawId] = value.split(':');
    const id = Number(rawId);
    if (!kind || !Number.isFinite(id)) {
      return null;
    }

    return this.availableCatalogItems().find((item) => item.kind === kind && item.id === id) ?? null;
  }

  private connectionPricingLabel(rule: PricingRuleRecord): string {
    const hours = Math.floor(rule.durationMinutes / 60);
    const minutes = rule.durationMinutes % 60;
    if (hours > 0 && minutes > 0) {
      return `Temps de connexion ${hours}h${minutes.toString().padStart(2, '0')}`;
    }
    if (hours > 0) {
      return `Temps de connexion ${hours}h`;
    }
    return `Temps de connexion ${minutes} min`;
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

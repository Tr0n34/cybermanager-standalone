import { Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { CustomerRecord } from '../../../customers/models/customer-record';
import { CustomersDesktopService } from '../../../customers/services/customers-desktop.service';
import { ProductRecord } from '../../../products/models/product-record';
import { TransportError as ProductTransportError } from '../../../products/models/product-record';
import { ProductsDesktopService } from '../../../products/services/products-desktop.service';
import { DebtRecord, PricingRuleRecord, SaleRecord } from '../../../sales/models/sales-record';
import { SalesDesktopService } from '../../../sales/services/sales-desktop.service';
import {
  SubscriptionOfferRecord,
  TransportError as SubscriptionTransportError,
} from '../../../subscriptions/models/subscription-offer-record';
import { SubscriptionsDesktopService } from '../../../subscriptions/services/subscriptions-desktop.service';
import { SessionRecord } from '../../models/session-record';
import { SessionsDesktopService } from '../../services/sessions-desktop.service';
import { WorkstationRecord } from '../../../workstations/models/workstation-record';
import { WorkstationsDesktopService } from '../../../workstations/services/workstations-desktop.service';

interface StartCustomerSuggestion {
  key: string;
  customerName: string;
  customerType: 'WALK_IN' | 'SUBSCRIBER';
  remainingMinutes: number;
}

interface SessionDisplaySaleRecord extends SaleRecord {
  sourceSaleIds: readonly number[];
  unitPriceCents: number;
}

@Component({
  selector: 'app-sessions-page',
  imports: [ReactiveFormsModule],
  templateUrl: './sessions-page.component.html',
  styleUrl: './sessions-page.component.css',
})
export class SessionsPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly destroyRef = inject(DestroyRef);
  private readonly sessionsDesktopService = inject(SessionsDesktopService);
  private readonly customersDesktopService = inject(CustomersDesktopService);
  private readonly salesDesktopService = inject(SalesDesktopService);
  private readonly productsDesktopService = inject(ProductsDesktopService);
  private readonly subscriptionsDesktopService = inject(SubscriptionsDesktopService);
  private readonly workstationsDesktopService = inject(WorkstationsDesktopService);

  protected readonly currentSessions = signal<readonly SessionRecord[]>([]);
  protected readonly workstations = signal<readonly WorkstationRecord[]>([]);
  protected readonly products = signal<readonly ProductRecord[]>([]);
  protected readonly pricingRules = signal<readonly PricingRuleRecord[]>([]);
  protected readonly subscriptionOffers = signal<readonly SubscriptionOfferRecord[]>([]);
  protected readonly allDaySales = signal<readonly SaleRecord[]>([]);
  protected readonly allOpenDebts = signal<readonly DebtRecord[]>([]);
  protected readonly startCustomerSuggestions = signal<readonly StartCustomerSuggestion[]>([]);
  protected readonly startSuggestionsOpen = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly message = signal('');
  protected readonly selectedSessionId = signal<number | null>(null);
  protected readonly selectedSessionSales = signal<readonly SaleRecord[]>([]);
  protected readonly selectedSessionDebts = signal<readonly DebtRecord[]>([]);
  protected readonly productModalOpen = signal(false);
  protected readonly subscriptionModalOpen = signal(false);
  protected readonly paymentModalOpen = signal(false);
  protected readonly sessionComments = signal<Record<number, string>>({});
  protected readonly sessionWorkstations = signal<Record<number, string>>({});
  protected readonly draggedSaleId = signal<number | null>(null);
  protected readonly dropTargetSaleId = signal<number | null>(null);
  protected readonly now = signal(Date.now());

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    customerType: this.formBuilder.nonNullable.control(''),
    status: this.formBuilder.nonNullable.control(''),
  });

  protected readonly startForm = this.formBuilder.group({
    customerName: this.formBuilder.nonNullable.control(''),
  });

  protected readonly productSaleForm = this.formBuilder.group({
    productId: this.formBuilder.nonNullable.control(0),
    quantity: this.formBuilder.nonNullable.control(1),
    createDebt: this.formBuilder.nonNullable.control(false),
  });

  protected readonly subscriptionSaleForm = this.formBuilder.group({
    offerId: this.formBuilder.nonNullable.control(0),
    createDebt: this.formBuilder.nonNullable.control(false),
  });

  protected readonly filteredCurrentSessions = computed(() => this.applyFilters(this.currentSessions()));
  protected readonly sessionSales = computed<readonly SessionDisplaySaleRecord[]>(() =>
    this.buildDisplaySales(this.selectedSessionSales()),
  );

  protected readonly sessionDaySalesTotal = computed(() =>
    this.sessionSales()
      .filter((sale) => !sale.debtCreated)
      .reduce((sum, sale) => sum + sale.amountCents, 0),
  );

  protected readonly sessionOpenDebtTotal = computed(() =>
    this.selectedSessionDebts().reduce((sum, debt) => sum + debt.amountCents, 0),
  );

  protected readonly selectedSessionTotalDue = computed(() =>
    this.paymentConnectionAmount() + this.sessionDaySalesTotal(),
  );

  protected readonly paymentConnectionAmount = computed(() => {
    const session = this.selectedSession();
    if (!session) {
      return 0;
    }
    return session.amountDueCents;
  });

  protected readonly paymentFinalTotal = computed(() => this.selectedSessionTotalDue());

  constructor() {
    void this.initializePage();

    const timer = window.setInterval(() => this.now.set(Date.now()), 1000);
    this.destroyRef.onDestroy(() => window.clearInterval(timer));
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected async load(): Promise<void> {
    const [sessions, sales, debts] = await Promise.all([
      this.sessionsDesktopService.current(),
      this.salesDesktopService.searchSales({ date: this.currentBusinessDate() }),
      this.salesDesktopService.searchDebts(),
    ]);
    this.currentSessions.set(sessions);
    this.allDaySales.set(sales);
    this.allOpenDebts.set(debts);

    if (this.selectedSessionId()) {
      const session = this.currentSessions().find((entry) => entry.id === this.selectedSessionId());
      if (session) {
        await this.loadDetailFor(session);
      } else {
        this.clearDetail();
      }
    }
  }

  protected async searchStartCustomers(): Promise<void> {
    const term = this.startForm.controls.customerName.getRawValue().trim();
    const [customers, sessions] = await Promise.all([
      this.customersDesktopService.search({
        term: term.length > 0 ? term : undefined,
      }),
      this.sessionsDesktopService.day(term.length > 0 ? term : undefined),
    ]);

    const suggestionsByName = new Map<string, StartCustomerSuggestion>();

    for (const customer of customers) {
      if (customer.customerType !== 'SUBSCRIBER' && customer.remainingMinutes <= 0) {
        continue;
      }
      suggestionsByName.set(customer.fullName.trim().toLowerCase(), {
        key: `customer-${customer.id}`,
        customerName: customer.fullName,
        customerType: customer.customerType,
        remainingMinutes: customer.remainingMinutes,
      });
    }

    for (const session of sessions) {
      if (session.customerType !== 'SUBSCRIBER' && session.creditMinutes <= 0) {
        continue;
      }

      const normalizedName = session.customerName.trim().toLowerCase();
      if (normalizedName.length === 0 || suggestionsByName.has(normalizedName)) {
        continue;
      }

      suggestionsByName.set(normalizedName, {
        key: `session-${session.id}`,
        customerName: session.customerName,
        customerType: session.customerType === 'SUBSCRIBER' ? 'SUBSCRIBER' : 'WALK_IN',
        remainingMinutes: session.creditMinutes,
      });
    }

    const suggestions = Array.from(suggestionsByName.values());
    this.startCustomerSuggestions.set(suggestions);
    this.startSuggestionsOpen.set(suggestions.length > 0);
  }

  protected hideStartCustomerSuggestions(): void {
    window.setTimeout(() => this.startSuggestionsOpen.set(false), 120);
  }

  protected selectStartCustomer(customer: StartCustomerSuggestion): void {
    this.startForm.patchValue({ customerName: customer.customerName });
    this.startCustomerSuggestions.set([
      customer,
      ...this.startCustomerSuggestions().filter((entry) => entry.key !== customer.key),
    ]);
    this.startSuggestionsOpen.set(false);
  }

  protected async start(): Promise<void> {
    const customerName = this.startForm.controls.customerName.getRawValue().trim();
    if (!customerName) {
      return;
    }

    const matchedCustomer = this.startCustomerSuggestions().find(
      (customer) => customer.customerName.toLowerCase() === customerName.toLowerCase(),
    );
    const customerType = matchedCustomer?.customerType ?? 'WALK_IN';

    await this.sessionsDesktopService.start(customerName, customerType);
    this.startForm.patchValue({ customerName: '' });
    this.startCustomerSuggestions.set([]);
    this.startSuggestionsOpen.set(false);
    this.message.set('Session demarree.');
    await this.load();
  }

  protected async toggleDetail(session: SessionRecord): Promise<void> {
    if (this.selectedSessionId() === session.id) {
      this.clearDetail();
      return;
    }

    this.selectedSessionId.set(session.id);
    await this.loadDetailFor(session);
  }

  protected async openPaymentFor(session: SessionRecord): Promise<void> {
    if (this.selectedSessionId() !== session.id) {
      this.selectedSessionId.set(session.id);
      await this.loadDetailFor(session);
    }
    await this.openPaymentModal();
  }

  protected async openProductModal(): Promise<void> {
    await this.reloadActiveCatalogs();
    const firstId = this.products()[0]?.id ?? 0;
    this.productSaleForm.setValue({ productId: firstId, quantity: 1, createDebt: false });
    this.productModalOpen.set(true);
  }

  protected async openProductFor(session: SessionRecord): Promise<void> {
    if (this.selectedSessionId() !== session.id) {
      this.selectedSessionId.set(session.id);
      await this.loadDetailFor(session);
    }
    await this.openProductModal();
  }

  protected closeProductModal(): void {
    this.productModalOpen.set(false);
  }

  protected async openSubscriptionModal(): Promise<void> {
    await this.reloadActiveCatalogs();
    const firstId = this.subscriptionOffers()[0]?.id ?? 0;
    this.subscriptionSaleForm.setValue({ offerId: firstId, createDebt: false });
    this.subscriptionModalOpen.set(true);
  }

  protected async openSubscriptionFor(session: SessionRecord): Promise<void> {
    if (this.selectedSessionId() !== session.id) {
      this.selectedSessionId.set(session.id);
      await this.loadDetailFor(session);
    }
    await this.openSubscriptionModal();
  }

  protected closeSubscriptionModal(): void {
    this.subscriptionModalOpen.set(false);
  }

  protected async openPaymentModal(): Promise<void> {
    this.paymentModalOpen.set(true);
  }

  protected closePaymentModal(): void {
    this.paymentModalOpen.set(false);
  }

  protected async createProductSale(): Promise<void> {
    const session = this.selectedSession();
    if (!session) {
      return;
    }

    const value = this.productSaleForm.getRawValue();
    const product = this.products().find((entry) => entry.id === Number(value.productId));
    const quantity = Math.max(1, Number(value.quantity) || 1);
    if (!product) {
      return;
    }

    try {
      const createdSale = await this.salesDesktopService.createSale({
        sessionId: session.id,
        customerName: session.customerName,
        saleType: 'PRODUCT',
        label: product.name,
        quantity,
        amountCents: product.priceCents * quantity,
        createDebt: value.createDebt,
      });
      this.addSaleLocally(this.normalizeCreatedSale(createdSale, session));
      this.productModalOpen.set(false);
      this.message.set('Produit rattache a la session.');
      void this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async createSubscriptionSale(): Promise<void> {
    const session = this.selectedSession();
    if (!session) {
      return;
    }

    const value = this.subscriptionSaleForm.getRawValue();
    const offer = this.subscriptionOffers().find((entry) => entry.id === Number(value.offerId));
    if (!offer) {
      return;
    }

    try {
      const createdSale = await this.salesDesktopService.createSale({
        sessionId: session.id,
        customerName: session.customerName,
        saleType: 'SUBSCRIPTION',
        label: offer.name,
        quantity: 1,
        amountCents: offer.priceCents,
        createDebt: value.createDebt,
      });
      this.addSaleLocally(this.normalizeCreatedSale(createdSale, session));
      this.subscriptionModalOpen.set(false);
      this.message.set('Abonnement rattache a la session.');
      void this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async toggleSaleDebt(sale: SaleRecord | SessionDisplaySaleRecord): Promise<void> {
    const session = this.selectedSession();
    if (!session) {
      return;
    }

    try {
      const saleIds = 'sourceSaleIds' in sale ? sale.sourceSaleIds : [sale.id];
      for (const saleId of saleIds) {
        const updatedSale = await this.salesDesktopService.toggleSaleDebt(saleId, !sale.debtCreated);
        this.replaceSaleLocally(updatedSale);
      }
      this.message.set(!sale.debtCreated ? 'Ligne passee en dette.' : 'Ligne repassee en vente normale.');
      void this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async removeSale(sale: SaleRecord | SessionDisplaySaleRecord): Promise<void> {
    const session = this.selectedSession();
    if (!session) {
      return;
    }

    try {
      const saleIds = 'sourceSaleIds' in sale ? sale.sourceSaleIds : [sale.id];
      for (const saleId of saleIds) {
        await this.salesDesktopService.deleteSale(saleId);
        this.removeSaleLocally(saleId);
      }
      this.message.set('Ligne supprimee.');
      void this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected canIncrementSale(sale: SessionDisplaySaleRecord): boolean {
    return (sale.saleType === 'PRODUCT' && sale.sourceSaleIds.length === 1) || sale.saleType === 'SUBSCRIPTION';
  }

  protected async incrementSaleQuantity(sale: SessionDisplaySaleRecord): Promise<void> {
    const session = this.selectedSession();
    if (!session || !this.canIncrementSale(sale)) {
      return;
    }

    try {
      const createdSale = await this.salesDesktopService.createSale({
        sessionId: session.id,
        customerName: session.customerName,
        saleType: sale.saleType,
        label: sale.label,
        quantity: 1,
        amountCents: sale.unitPriceCents,
        createDebt: sale.debtCreated,
      });
      if (sale.saleType === 'PRODUCT') {
        await this.salesDesktopService.mergeSaleLines(createdSale.id, sale.id);
      }
      this.message.set('Quantite augmentee.');
      await this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async deleteSession(session: SessionRecord): Promise<void> {
    try {
      await this.sessionsDesktopService.delete(session.id);
      this.removeSessionLocally(session.id);
      this.message.set('Session supprimee.');
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected isMergeableSale(sale: SaleRecord): boolean {
    return sale.saleType === 'PRODUCT';
  }

  protected canDropOnSale(target: SaleRecord): boolean {
    const source = this.draggedSale();
    return this.areMergeableSales(source, target);
  }

  protected startSaleDrag(sale: SaleRecord): void {
    if (!this.isMergeableSale(sale)) {
      return;
    }
    this.draggedSaleId.set(sale.id);
    this.dropTargetSaleId.set(null);
  }

  protected endSaleDrag(): void {
    this.draggedSaleId.set(null);
    this.dropTargetSaleId.set(null);
  }

  protected handleSaleDragOver(event: DragEvent, target: SaleRecord): void {
    if (!this.canDropOnSale(target)) {
      return;
    }
    event.preventDefault();
    this.dropTargetSaleId.set(target.id);
  }

  protected clearSaleDropTarget(targetId?: number): void {
    if (targetId == null || this.dropTargetSaleId() === targetId) {
      this.dropTargetSaleId.set(null);
    }
  }

  protected async dropSaleOn(target: SaleRecord): Promise<void> {
    const source = this.draggedSale();
    this.dropTargetSaleId.set(null);
    this.draggedSaleId.set(null);

    if (!source || !this.areMergeableSales(source, target)) {
      return;
    }
    const sourceSale = source;

    const session = this.selectedSession();
    if (!session) {
      return;
    }

    try {
      await this.salesDesktopService.mergeSaleLines(sourceSale.id, target.id);
      this.message.set('Lignes produit fusionnees.');
      await this.refreshSessionState(session.id);
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected isSaleDropTarget(saleId: number): boolean {
    return this.dropTargetSaleId() === saleId;
  }

  protected async togglePause(session: SessionRecord): Promise<void> {
    if (session.paused) {
      await this.sessionsDesktopService.resume(session.id);
    } else {
      await this.sessionsDesktopService.pause(session.id);
    }
    await this.load();
  }

  protected async stop(sessionId: number): Promise<void> {
    try {
      await this.sessionsDesktopService.stop(sessionId);
      this.message.set('Session arretee.');
      await this.load();
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async confirmPayment(): Promise<void> {
    const session = this.selectedSession();
    if (!session) {
      return;
    }

    try {
      await this.sessionsDesktopService.pay(session.id);
      this.paymentModalOpen.set(false);
      this.message.set('Session reglee.');
      await this.load();
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected isDetailOpen(sessionId: number): boolean {
    return this.selectedSessionId() === sessionId;
  }

  protected selectedSession(): SessionRecord | null {
    const id = this.selectedSessionId();
    if (id === null) {
      return null;
    }
    return this.currentSessions().find((session) => session.id === id) ?? null;
  }

  protected money(value: number): string {
    return `${(value / 100).toFixed(2)} €`;
  }

  protected saleTypeLabel(sale: SaleRecord): string {
    switch (sale.saleType) {
      case 'SUBSCRIPTION':
        return 'Abonnement';
      case 'PRODUCT':
        return 'Produit';
      case 'CONNECTION_TIME':
        return 'Connexion';
      default:
        return sale.saleType;
    }
  }

  protected statusLabel(session: SessionRecord): string {
    return session.paused ? 'Pause' : session.state;
  }

  protected consumedLabel(session: SessionRecord): string {
    return this.formatDuration(this.consumedSeconds(session));
  }

  protected remainingCreditLabel(session: SessionRecord): string {
    return this.formatDuration(Math.max(this.remainingCreditMinutes(session), 0) * 60);
  }

  protected liveAmountDue(session: SessionRecord): string {
    return this.money(this.totalDueForSession(session));
  }

  protected commentFor(sessionId: number): string {
    return this.sessionComments()[sessionId] ?? this.sessionById(sessionId)?.comment ?? '';
  }

  protected workstationFor(sessionId: number): string {
    return this.sessionWorkstations()[sessionId] ?? this.sessionById(sessionId)?.workstationName ?? '';
  }

  protected updateComment(sessionId: number, value: string): void {
    this.sessionComments.update((comments) => ({
      ...comments,
      [sessionId]: value,
    }));
  }

  protected updateWorkstationInput(sessionId: number, value: string): void {
    this.sessionWorkstations.update((entries) => ({
      ...entries,
      [sessionId]: value,
    }));
  }

  protected async persistComment(sessionId: number): Promise<void> {
    const session = this.sessionById(sessionId);
    if (!session) {
      return;
    }

    const nextComment = this.commentFor(sessionId).trim();
    const savedComment = session.comment.trim();
    if (nextComment === savedComment) {
      return;
    }

    try {
      const updatedSession = await this.sessionsDesktopService.updateComment(sessionId, nextComment);
      this.currentSessions.update((sessions) =>
        sessions.map((entry) => (entry.id === updatedSession.id ? updatedSession : entry)),
      );
      this.sessionComments.update((comments) => ({
        ...comments,
        [sessionId]: updatedSession.comment,
      }));
      this.message.set('Commentaire enregistre.');
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected async persistWorkstation(sessionId: number): Promise<void> {
    const session = this.sessionById(sessionId);
    if (!session) {
      return;
    }

    const nextValue = this.workstationFor(sessionId).trim();
    const savedValue = (session.workstationName ?? '').trim();
    if (nextValue === savedValue) {
      return;
    }

    const matchedWorkstation =
      nextValue.length === 0
        ? null
        : this.workstations().find((entry) => entry.name.toLowerCase() === nextValue.toLowerCase()) ?? null;

    if (nextValue.length > 0 && !matchedWorkstation) {
      this.sessionWorkstations.update((entries) => ({
        ...entries,
        [sessionId]: session.workstationName ?? '',
      }));
      this.message.set('Poste introuvable.');
      return;
    }

    try {
      const updatedSession = await this.sessionsDesktopService.updateWorkstation(
        sessionId,
        matchedWorkstation?.id ?? null,
      );
      this.currentSessions.update((sessions) =>
        sessions.map((entry) => (entry.id === updatedSession.id ? updatedSession : entry)),
      );
      this.sessionWorkstations.update((entries) => ({
        ...entries,
        [sessionId]: updatedSession.workstationName ?? '',
      }));
      this.message.set('Poste enregistre.');
    } catch (error) {
      this.message.set(this.readErrorMessage(error));
    }
  }

  protected canPay(session: SessionRecord): boolean {
    return session.state === 'Terminee';
  }

  protected amountDueValue(session: SessionRecord): number {
    return session.amountDueCents;
  }

  private async initializePage(): Promise<void> {
    await Promise.all([this.reloadActiveCatalogs(), this.loadWorkstations(), this.loadPricingRules()]);
    await this.load();
  }

  private async loadDetailFor(session: SessionRecord): Promise<void> {
    try {
      const [sales, debts] = await Promise.all([
        this.salesDesktopService.searchSales({ date: this.currentBusinessDate(), term: session.customerName }),
        this.salesDesktopService.searchDebts(session.customerName),
      ]);
      this.selectedSessionSales.set(
        sales.filter(
          (entry) =>
            entry.customerName.toLowerCase() === session.customerName.toLowerCase() &&
            (entry.sessionId == null || entry.sessionId === session.id),
        ),
      );
      this.selectedSessionDebts.set(
        debts.filter(
          (entry) =>
            entry.customerName.toLowerCase() === session.customerName.toLowerCase() &&
            (entry.sessionId == null || entry.sessionId === session.id),
        ),
      );
    } catch {
      this.selectedSessionSales.set([]);
      this.selectedSessionDebts.set([]);
    }
  }

  private clearDetail(): void {
    this.selectedSessionId.set(null);
    this.selectedSessionSales.set([]);
    this.selectedSessionDebts.set([]);
    this.productModalOpen.set(false);
    this.subscriptionModalOpen.set(false);
    this.paymentModalOpen.set(false);
  }

  private async reloadActiveCatalogs(): Promise<void> {
    const [products, offers] = await Promise.all([
      this.productsDesktopService.search({ status: 'ACTIVE' }),
      this.subscriptionsDesktopService.search({ status: 'ACTIVE' }),
    ]);
    this.products.set(products);
    this.subscriptionOffers.set(offers);
  }

  private async loadWorkstations(): Promise<void> {
    this.workstations.set(await this.workstationsDesktopService.search({}));
  }

  private async loadPricingRules(): Promise<void> {
    try {
      const pricingRules = await this.salesDesktopService.getPricing();
      this.pricingRules.set([...pricingRules].sort((left, right) => left.durationMinutes - right.durationMinutes));
    } catch {
      this.pricingRules.set([]);
    }
  }

  private async refreshSessionState(sessionId: number): Promise<void> {
    await this.load();
    const refreshedSession = this.currentSessions().find((entry) => entry.id === sessionId);
    if (refreshedSession) {
      await this.loadDetailFor(refreshedSession);
    }
  }

  private consumedSeconds(session: SessionRecord): number {
    this.now();

    if (session.endedAt || session.paused) {
      return session.consumedSeconds;
    }

    const startedAt = this.parseDate(session.startedAt);
    if (!startedAt) {
      return session.consumedSeconds;
    }

    return Math.max(session.consumedSeconds, Math.floor((Date.now() - startedAt.getTime()) / 1000));
  }

  private formatDuration(totalSeconds: number): string {
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = totalSeconds % 60;
    return `${`${hours}`.padStart(2, '0')}:${`${minutes}`.padStart(2, '0')}:${`${seconds}`.padStart(2, '0')}`;
  }

  private parseDate(value: string): Date | null {
    const match = value.match(
      /^(?<day>\d{2})\/(?<month>\d{2})\/(?<year>\d{4}) (?<hours>\d{2}):(?<minutes>\d{2})(?::(?<seconds>\d{2}))?$/,
    );
    if (!match?.groups) {
      return null;
    }

    const date = new Date(
      Number(match.groups['year']),
      Number(match.groups['month']) - 1,
      Number(match.groups['day']),
      Number(match.groups['hours']),
      Number(match.groups['minutes']),
      Number(match.groups['seconds'] ?? '0'),
      0,
    );
    return Number.isNaN(date.getTime()) ? null : date;
  }

  private totalDueForSession(session: SessionRecord): number {
    return this.connectionAmountDue(session) + this.sessionSalesTotal(session);
  }

  private remainingCreditMinutes(session: SessionRecord): number {
    return Math.max(session.creditMinutes - Math.ceil(this.consumedSeconds(session) / 60), 0);
  }

  private sessionSalesTotal(session: SessionRecord): number {
    return this.allDaySales()
      .filter(
        (sale) =>
          !sale.debtCreated &&
          sale.customerName.toLowerCase() === session.customerName.toLowerCase() &&
          (sale.sessionId == null || sale.sessionId === session.id),
      )
      .reduce((sum, sale) => sum + sale.amountCents, 0);
  }

  private connectionAmountDue(session: SessionRecord): number {
    const pricingRules = this.pricingRules();
    if (!pricingRules.length) {
      return session.amountDueCents;
    }

    const consumedMinutes = Math.ceil(this.consumedSeconds(session) / 60);
    const overflowMinutes = Math.max(consumedMinutes - Math.max(session.creditMinutes, 0), 0);
    if (overflowMinutes <= 0) {
      return 0;
    }

    const calculated = this.calculateConnectionPrice(pricingRules, overflowMinutes);
    return calculated ?? session.amountDueCents;
  }

  private calculateConnectionPrice(
    pricingRules: readonly PricingRuleRecord[],
    durationMinutes: number,
  ): number | null {
    if (durationMinutes <= 0) {
      return 0;
    }

    const orderedRules = pricingRules
      .filter((rule) => rule.durationMinutes > 0 && rule.priceCents > 0)
      .slice()
      .sort((left, right) => left.durationMinutes - right.durationMinutes);

    const smallestRule = orderedRules[0];
    if (!smallestRule) {
      return null;
    }

    let remainingMinutes = durationMinutes;
    let totalPriceCents = 0;

    for (let index = orderedRules.length - 1; index >= 0; index -= 1) {
      const rule = orderedRules[index];
      if (!rule || remainingMinutes < rule.durationMinutes) {
        continue;
      }

      const periodCount = Math.floor(remainingMinutes / rule.durationMinutes);
      totalPriceCents += periodCount * rule.priceCents;
      remainingMinutes %= rule.durationMinutes;
    }

    if (remainingMinutes > 0) {
      const additionalPeriods = Math.ceil(remainingMinutes / smallestRule.durationMinutes);
      totalPriceCents += additionalPeriods * smallestRule.priceCents;
    }

    return totalPriceCents;
  }

  private sessionDebtTotal(session: SessionRecord): number {
    return this.allOpenDebts()
      .filter(
        (debt) =>
          debt.customerName.toLowerCase() === session.customerName.toLowerCase() &&
          (debt.sessionId == null || debt.sessionId === session.id),
      )
      .reduce((sum, debt) => sum + debt.amountCents, 0);
  }

  private applyFilters(records: readonly SessionRecord[]): readonly SessionRecord[] {
    const filters = this.filtersForm.getRawValue();
    const term = filters.term.trim().toLowerCase();
    const customerType = filters.customerType.trim().toUpperCase();
    const status = filters.status.trim().toUpperCase();

    return records.filter((record) => {
      const matchesTerm =
        term.length === 0 ||
        record.customerName.toLowerCase().includes(term) ||
        record.state.toLowerCase().includes(term);
      const matchesCustomerType =
        customerType.length === 0 || record.customerType.toUpperCase() === customerType;
      const recordStatus = record.paused ? 'PAUSED' : record.state.toUpperCase();
      const matchesStatus = status.length === 0 || recordStatus.includes(status);
      return matchesTerm && matchesCustomerType && matchesStatus;
    });
  }

  private currentBusinessDate(): string {
    const now = new Date();
    const year = now.getFullYear();
    const month = `${now.getMonth() + 1}`.padStart(2, '0');
    const day = `${now.getDate()}`.padStart(2, '0');
    return `${year}-${month}-${day}`;
  }

  private readErrorMessage(error: unknown): string {
    if (typeof error === 'object' && error && 'message' in error) {
      return (error as ProductTransportError | SubscriptionTransportError).message;
    }

    return 'Une erreur technique est survenue.';
  }

  private draggedSale(): SaleRecord | null {
    const saleId = this.draggedSaleId();
    if (saleId == null) {
      return null;
    }
    return this.sessionSales().find((sale) => sale.id === saleId) ?? null;
  }

  private areMergeableSales(source: SaleRecord | null, target: SaleRecord): boolean {
    if (!source || source.id === target.id) {
      return false;
    }

    return (
      source.saleType === 'PRODUCT' &&
      target.saleType === 'PRODUCT' &&
      source.debtCreated === target.debtCreated &&
      source.label.trim().toLowerCase() === target.label.trim().toLowerCase() &&
      source.amountCents === target.amountCents
    );
  }

  private sessionById(sessionId: number): SessionRecord | null {
    return this.currentSessions().find((session) => session.id === sessionId) ?? null;
  }

  private addSaleLocally(sale: SaleRecord): void {
    this.selectedSessionSales.update((sales) => [sale, ...sales.filter((entry) => entry.id !== sale.id)]);
    this.allDaySales.update((sales) => [sale, ...sales.filter((entry) => entry.id !== sale.id)]);
    if (sale.debtCreated) {
      this.upsertDebtLocally(this.toDebtRecord(sale));
      return;
    }
    this.removeDebtLocally(sale.id);
  }

  private replaceSaleLocally(sale: SaleRecord): void {
    this.selectedSessionSales.update((sales) => sales.map((entry) => (entry.id === sale.id ? sale : entry)));
    this.allDaySales.update((sales) => sales.map((entry) => (entry.id === sale.id ? sale : entry)));
    if (sale.debtCreated) {
      this.upsertDebtLocally(this.toDebtRecord(sale));
      return;
    }
    this.removeDebtLocally(sale.id);
  }

  private removeSaleLocally(saleId: number): void {
    this.selectedSessionSales.update((sales) => sales.filter((entry) => entry.id !== saleId));
    this.allDaySales.update((sales) => sales.filter((entry) => entry.id !== saleId));
    this.removeDebtLocally(saleId);
  }

  private upsertDebtLocally(debt: DebtRecord): void {
    this.selectedSessionDebts.update((debts) => [debt, ...debts.filter((entry) => entry.saleId !== debt.saleId)]);
    this.allOpenDebts.update((debts) => [debt, ...debts.filter((entry) => entry.saleId !== debt.saleId)]);
  }

  private removeDebtLocally(saleId: number): void {
    this.selectedSessionDebts.update((debts) => debts.filter((entry) => entry.saleId !== saleId));
    this.allOpenDebts.update((debts) => debts.filter((entry) => entry.saleId !== saleId));
  }

  private toDebtRecord(sale: SaleRecord): DebtRecord {
    return {
      id: sale.id,
      saleId: sale.id,
      sessionId: sale.sessionId ?? null,
      customerName: sale.customerName,
      label: sale.label,
      amountCents: sale.amountCents,
      createdAt: sale.createdAt,
      status: 'OPEN',
    };
  }

  private removeSessionLocally(sessionId: number): void {
    this.currentSessions.update((sessions) => sessions.filter((entry) => entry.id !== sessionId));
    this.allDaySales.update((sales) => sales.filter((entry) => entry.sessionId !== sessionId));
    this.allOpenDebts.update((debts) => debts.filter((entry) => entry.sessionId !== sessionId));
    this.sessionComments.update((comments) => {
      const next = { ...comments };
      delete next[sessionId];
      return next;
    });
    this.sessionWorkstations.update((entries) => {
      const next = { ...entries };
      delete next[sessionId];
      return next;
    });
    if (this.selectedSessionId() === sessionId) {
      this.clearDetail();
    }
  }

  private normalizeCreatedSale(sale: SaleRecord, session: SessionRecord): SaleRecord {
    return {
      ...sale,
      sessionId: sale.sessionId ?? session.id,
      customerName: sale.customerName || session.customerName,
    };
  }

  private buildDisplaySales(sales: readonly SaleRecord[]): readonly SessionDisplaySaleRecord[] {
    const groupedDebtSales = new Map<string, SessionDisplaySaleRecord>();
    const orderedSales: SessionDisplaySaleRecord[] = [];

    for (const sale of sales) {
      const unitPriceCents =
        sale.quantity > 0 ? Math.round(sale.amountCents / sale.quantity) : sale.amountCents;
      if (!sale.debtCreated && sale.saleType !== 'SUBSCRIPTION') {
        orderedSales.push({
          ...sale,
          sourceSaleIds: [sale.id],
          unitPriceCents,
        });
        continue;
      }

      const groupKey = [
        sale.saleType.trim().toUpperCase(),
        sale.label.trim().toLowerCase(),
        `${unitPriceCents}`,
      ].join('::');
      const existing = groupedDebtSales.get(groupKey);
      if (!existing) {
        const groupedSale: SessionDisplaySaleRecord = {
          ...sale,
          sourceSaleIds: [sale.id],
          unitPriceCents,
        };
        groupedDebtSales.set(groupKey, groupedSale);
        orderedSales.push(groupedSale);
        continue;
      }

      existing.quantity += sale.quantity;
      existing.amountCents += sale.amountCents;
      existing.sourceSaleIds = [...existing.sourceSaleIds, sale.id];
    }

    return orderedSales;
  }
}

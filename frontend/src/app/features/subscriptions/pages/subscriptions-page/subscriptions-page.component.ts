import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { SubscriptionOfferRecord, TransportError } from '../../models/subscription-offer-record';
import { SubscriptionsDesktopService } from '../../services/subscriptions-desktop.service';

@Component({
  selector: 'app-subscriptions-page',
  imports: [ReactiveFormsModule],
  templateUrl: './subscriptions-page.component.html',
  styleUrl: './subscriptions-page.component.css',
})
export class SubscriptionsPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly subscriptionsDesktopService = inject(SubscriptionsDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly editModalOpen = signal(false);
  protected readonly selectedOfferId = signal<number | null>(null);
  protected readonly offers = signal<readonly SubscriptionOfferRecord[]>([]);
  protected readonly currentPage = signal(1);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    status: this.formBuilder.nonNullable.control('' as '' | 'ACTIVE' | 'DISABLED'),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    name: this.formBuilder.nonNullable.control(''),
    priceCents: this.formBuilder.nonNullable.control(1500),
    includedMinutes: this.formBuilder.nonNullable.control(120),
    vatRatePercent: this.formBuilder.nonNullable.control(20),
  });

  constructor() {
    void this.loadOffers();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    this.currentPage.set(1);
    void this.loadOffers();
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedOfferId.set(null);
    this.editModalOpen.set(false);
    this.createModalOpen.set(true);
    this.editorForm.setValue({
      id: null,
      name: '',
      priceCents: 1500,
      includedMinutes: 120,
      vatRatePercent: 20,
    });
  }

  protected async openEdition(offerId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const offer = await this.subscriptionsDesktopService.getDetails(offerId);
      this.selectedOfferId.set(offer.id);
      this.createModalOpen.set(false);
      this.editModalOpen.set(true);
      this.editorForm.setValue({
        id: offer.id,
        name: offer.name,
        priceCents: offer.priceCents,
        includedMinutes: offer.includedMinutes,
        vatRatePercent: offer.vatRatePercent,
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.selectedOfferId.set(null);
    this.errorMessage.set('');
  }

  protected closeEditModal(): void {
    this.editModalOpen.set(false);
    this.selectedOfferId.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (value.id) {
        await this.subscriptionsDesktopService.update({
          id: value.id,
          name: value.name,
          priceCents: value.priceCents,
          includedMinutes: value.includedMinutes,
          vatRatePercent: value.vatRatePercent,
        });
        this.successMessage.set("Offre d'abonnement mise a jour.");
      } else {
        await this.subscriptionsDesktopService.create({
          name: value.name,
          priceCents: value.priceCents,
          includedMinutes: value.includedMinutes,
          vatRatePercent: value.vatRatePercent,
        });
        this.successMessage.set("Offre d'abonnement creee.");
        this.revealCreatedOffer();
      }

      await this.loadOffers();
      if (value.id) {
        this.closeEditModal();
      } else {
        this.closeCreateModal();
      }
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.saving.set(false);
    }
  }

  protected async toggleOfferStatus(offer: SubscriptionOfferRecord): Promise<void> {
    this.errorMessage.set('');

    try {
      if (offer.status === 'ACTIVE') {
        await this.subscriptionsDesktopService.disable(offer.id);
      } else {
        await this.subscriptionsDesktopService.enable(offer.id);
      }

      this.successMessage.set(
        offer.status === 'ACTIVE' ? "Offre d'abonnement desactivee." : "Offre d'abonnement reactivee.",
      );
      await this.loadOffers();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected async deleteSelectedOffer(): Promise<void> {
    const id = this.editorForm.getRawValue().id;
    if (!id) {
      return;
    }

    this.errorMessage.set('');

    try {
      await this.subscriptionsDesktopService.delete(id);
      this.successMessage.set("Offre d'abonnement supprimee.");
      await this.loadOffers();
      this.closeEditModal();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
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

  protected visibleOffers(): readonly SubscriptionOfferRecord[] {
    const start = (this.currentPage() - 1) * this.pageSize();
    return this.offers().slice(start, start + this.pageSize());
  }

  protected totalPages(): number {
    return Math.max(1, Math.ceil(this.offers().length / this.pageSize()));
  }

  protected hasMultiplePages(): boolean {
    return this.totalPages() > 1;
  }

  protected moneyLabel(priceCents: number): string {
    return `${(priceCents / 100).toFixed(2)} €`;
  }

  protected durationLabel(includedMinutes: number): string {
    return `${includedMinutes} min`;
  }

  private async loadOffers(): Promise<void> {
    this.loading.set(true);

    try {
      const value = this.filtersForm.getRawValue();
      const offers = await this.subscriptionsDesktopService.search({
        term: value.term,
        status: value.status,
      });
      this.offers.set(offers);
      this.currentPage.set(Math.min(this.currentPage(), Math.max(1, this.totalPages())));
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.loading.set(false);
    }
  }

  private readErrorMessage(error: unknown): string {
    if (typeof error === 'object' && error && 'message' in error) {
      return (error as TransportError).message;
    }

    return 'Une erreur technique est survenue.';
  }

  private pageSize(): number {
    return Number(this.filtersForm.getRawValue().pageSize || 10);
  }

  private revealCreatedOffer(): void {
    this.currentPage.set(1);
    this.filtersForm.patchValue({
      term: '',
      status: '',
    });
  }
}

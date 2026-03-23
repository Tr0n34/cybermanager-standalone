import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { ProductTypeRecord, TransportError } from '../../models/product-record';
import { ProductsDesktopService } from '../../services/products-desktop.service';

@Component({
  selector: 'app-product-types-page',
  imports: [ReactiveFormsModule],
  templateUrl: './product-types-page.component.html',
  styleUrl: './product-types-page.component.css',
})
export class ProductTypesPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly productsDesktopService = inject(ProductsDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly editModalOpen = signal(false);
  protected readonly selectedTypeId = signal<number | null>(null);
  protected readonly productTypes = signal<readonly ProductTypeRecord[]>([]);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    name: this.formBuilder.nonNullable.control(''),
    vatRatePercent: this.formBuilder.nonNullable.control(20),
  });

  constructor() {
    void this.loadProductTypes();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    void this.loadProductTypes();
  }

  protected openCreateModal(): void {
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedTypeId.set(null);
    this.editModalOpen.set(false);
    this.createModalOpen.set(true);
    this.editorForm.setValue({
      id: null,
      name: '',
      vatRatePercent: 20,
    });
  }

  protected async openEdition(productTypeId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const productType = await this.productsDesktopService.getProductTypeDetails(productTypeId);
      this.selectedTypeId.set(productType.id);
      this.createModalOpen.set(false);
      this.editModalOpen.set(true);
      this.editorForm.setValue({
        id: productType.id,
        name: productType.name,
        vatRatePercent: productType.vatRatePercent,
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.selectedTypeId.set(null);
    this.errorMessage.set('');
  }

  protected closeEditModal(): void {
    this.editModalOpen.set(false);
    this.selectedTypeId.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();
    const vatRatePercent = this.normalizeVatRate(value.vatRatePercent);

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      if (value.id) {
        await this.productsDesktopService.updateProductType({
          id: value.id,
          name: value.name,
          vatRatePercent,
        });
        this.successMessage.set('Type de produit mis a jour.');
      } else {
        await this.productsDesktopService.createProductType({
          name: value.name,
          vatRatePercent,
        });
        this.successMessage.set('Type de produit cree.');
      }

      await this.loadProductTypes();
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

  protected async deleteSelectedProductType(): Promise<void> {
    const id = this.editorForm.getRawValue().id;
    if (!id) {
      return;
    }

    this.errorMessage.set('');

    try {
      await this.productsDesktopService.deleteProductType(id);
      this.successMessage.set('Type de produit supprime.');
      await this.loadProductTypes();
      this.closeEditModal();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  private async loadProductTypes(): Promise<void> {
    this.loading.set(true);

    try {
      this.productTypes.set(
        await this.productsDesktopService.searchProductTypes(this.filtersForm.controls.term.getRawValue()),
      );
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

  private normalizeVatRate(value: number): number {
    if (!Number.isFinite(value)) {
      return 0;
    }

    return Math.round(value * 100) / 100;
  }
}

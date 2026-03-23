import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule } from '@angular/forms';

import { ProductRecord, ProductTypeRecord, TransportError } from '../../models/product-record';
import { ProductsDesktopService } from '../../services/products-desktop.service';

@Component({
  selector: 'app-products-page',
  imports: [ReactiveFormsModule],
  templateUrl: './products-page.component.html',
  styleUrl: './products-page.component.css',
})
export class ProductsPageComponent {
  private readonly formBuilder = inject(FormBuilder);
  private readonly productsDesktopService = inject(ProductsDesktopService);

  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  protected readonly filtersOpen = signal(false);
  protected readonly createModalOpen = signal(false);
  protected readonly editModalOpen = signal(false);
  protected readonly selectedProductId = signal<number | null>(null);
  protected readonly products = signal<readonly ProductRecord[]>([]);
  protected readonly productTypes = signal<readonly ProductTypeRecord[]>([]);
  protected readonly currentPage = signal(1);
  protected readonly errorMessage = signal('');
  protected readonly successMessage = signal('');

  protected readonly filtersForm = this.formBuilder.group({
    term: this.formBuilder.nonNullable.control(''),
    productTypeId: this.formBuilder.control<number | null>(null),
    status: this.formBuilder.nonNullable.control('' as '' | 'ACTIVE' | 'DISABLED'),
    pageSize: this.formBuilder.nonNullable.control(10),
  });

  protected readonly editorForm = this.formBuilder.group({
    id: this.formBuilder.control<number | null>(null),
    name: this.formBuilder.nonNullable.control(''),
    productTypeId: this.formBuilder.control<number | null>(null),
    priceCents: this.formBuilder.nonNullable.control(150),
  });

  constructor() {
    void this.initialize();
  }

  protected toggleFilters(): void {
    this.filtersOpen.update((value) => !value);
  }

  protected onFiltersChanged(): void {
    this.currentPage.set(1);
    void this.loadProducts();
  }

  protected openCreateModal(): void {
    if (!this.productTypes().length) {
      this.errorMessage.set("Creez d'abord un type de produit avant d'ajouter un produit.");
      return;
    }
    this.errorMessage.set('');
    this.successMessage.set('');
    this.selectedProductId.set(null);
    this.editModalOpen.set(false);
    this.createModalOpen.set(true);
    this.editorForm.setValue({
      id: null,
      name: '',
      productTypeId: this.productTypes()[0]?.id ?? null,
      priceCents: 150,
    });
  }

  protected async openEdition(productId: number): Promise<void> {
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const product = await this.productsDesktopService.getDetails(productId);
      this.selectedProductId.set(product.id);
      this.createModalOpen.set(false);
      this.editModalOpen.set(true);
      this.editorForm.setValue({
        id: product.id,
        name: product.name,
        productTypeId: product.productTypeId,
        priceCents: product.priceCents,
      });
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected closeCreateModal(): void {
    this.createModalOpen.set(false);
    this.selectedProductId.set(null);
    this.errorMessage.set('');
  }

  protected closeEditModal(): void {
    this.editModalOpen.set(false);
    this.selectedProductId.set(null);
    this.errorMessage.set('');
  }

  protected async submit(): Promise<void> {
    const value = this.editorForm.getRawValue();

    this.saving.set(true);
    this.errorMessage.set('');
    this.successMessage.set('');

    try {
      const productType = this.productTypes().find((entry) => entry.id === value.productTypeId);
      const normalizedCategory = productType?.name ?? '';
      if (value.id) {
        await this.productsDesktopService.update({
          id: value.id,
          name: value.name,
          category: normalizedCategory,
          productTypeId: value.productTypeId ?? 0,
          priceCents: value.priceCents,
        });
        this.successMessage.set('Produit mis a jour.');
      } else {
        await this.productsDesktopService.create({
          name: value.name,
          category: normalizedCategory,
          productTypeId: value.productTypeId ?? 0,
          priceCents: value.priceCents,
        });
        this.successMessage.set('Produit cree.');
        this.revealCreatedProduct();
      }

      await this.loadProducts();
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

  protected async toggleProductStatus(product: ProductRecord): Promise<void> {
    this.errorMessage.set('');

    try {
      if (product.status === 'ACTIVE') {
        await this.productsDesktopService.disable(product.id);
      } else {
        await this.productsDesktopService.enable(product.id);
      }

      this.successMessage.set(product.status === 'ACTIVE' ? 'Produit desactive.' : 'Produit reactive.');
      await this.loadProducts();
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    }
  }

  protected async deleteSelectedProduct(): Promise<void> {
    const id = this.editorForm.getRawValue().id;
    if (!id) {
      return;
    }

    this.errorMessage.set('');

    try {
      await this.productsDesktopService.delete(id);
      this.successMessage.set('Produit supprime.');
      await this.loadProducts();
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

  protected visibleProducts(): readonly ProductRecord[] {
    const start = (this.currentPage() - 1) * this.pageSize();
    return this.products().slice(start, start + this.pageSize());
  }

  protected totalPages(): number {
    return Math.max(1, Math.ceil(this.products().length / this.pageSize()));
  }

  protected hasMultiplePages(): boolean {
    return this.totalPages() > 1;
  }

  protected priceLabel(priceCents: number): string {
    return `${(priceCents / 100).toFixed(2)} €`;
  }

  private async loadProducts(): Promise<void> {
    this.loading.set(true);

    try {
      const value = this.filtersForm.getRawValue();
      const products = await this.productsDesktopService.search({
        term: value.term,
        status: value.status,
      });
      this.products.set(
        value.productTypeId
          ? products.filter((product) => product.productTypeId === value.productTypeId)
          : products,
      );
      this.currentPage.set(Math.min(this.currentPage(), Math.max(1, this.totalPages())));
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
    } finally {
      this.loading.set(false);
    }
  }

  private async initialize(): Promise<void> {
    await this.loadProductTypes();
    await this.loadProducts();
  }

  private async loadProductTypes(): Promise<void> {
    try {
      this.productTypes.set(await this.productsDesktopService.searchProductTypes());
    } catch (error) {
      this.errorMessage.set(this.readErrorMessage(error));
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

  private revealCreatedProduct(): void {
    this.currentPage.set(1);
    this.filtersForm.patchValue({
      term: '',
      productTypeId: null,
      status: '',
    });
  }
}

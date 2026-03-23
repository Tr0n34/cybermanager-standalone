import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import {
  ProductFilters,
  ProductRecord,
  ProductTypeRecord,
  ProductTypeUpsertPayload,
  ProductUpsertPayload,
} from '../models/product-record';

@Injectable({ providedIn: 'root' })
export class ProductsDesktopService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async search(filters: ProductFilters): Promise<ProductRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    return this.desktopBridgeService.invoke<ProductRecord[]>('search_products', {
      query: {
        term: filters.term?.trim() || null,
        category: filters.category?.trim() || null,
        status: filters.status || null,
      },
    });
  }

  async getDetails(id: number): Promise<ProductRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    return this.desktopBridgeService.invoke<ProductRecord>('get_product_details', { id });
  }

  async create(payload: ProductUpsertPayload): Promise<ProductRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    return this.desktopBridgeService.invoke<ProductRecord>('create_product', { command: payload });
  }

  async update(payload: ProductUpsertPayload): Promise<ProductRecord> {
    if (!payload.id) {
      throw createTransportError('VALIDATION_ERROR', 'Identifiant produit manquant.', 400);
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    return this.desktopBridgeService.invoke<ProductRecord>('update_product', { command: payload });
  }

  async enable(id: number): Promise<ProductRecord> {
    return this.toggleStatus(id, 'ACTIVE', 'enable_product');
  }

  async disable(id: number): Promise<ProductRecord> {
    return this.toggleStatus(id, 'DISABLED', 'disable_product');
  }

  async delete(id: number): Promise<void> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    await this.desktopBridgeService.invoke<void>('delete_product', { id });
  }

  async searchProductTypes(term = ''): Promise<ProductTypeRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des types de produits');
    }

    return this.desktopBridgeService.invoke<ProductTypeRecord[]>('search_product_types', {
      query: { term: term.trim() || null },
    });
  }

  async getProductTypeDetails(id: number): Promise<ProductTypeRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des types de produits');
    }

    return this.desktopBridgeService.invoke<ProductTypeRecord>('get_product_type_details', { id });
  }

  async createProductType(payload: ProductTypeUpsertPayload): Promise<ProductTypeRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des types de produits');
    }

    return this.desktopBridgeService.invoke<ProductTypeRecord>('create_product_type', {
      command: payload,
    });
  }

  async updateProductType(payload: ProductTypeUpsertPayload): Promise<ProductTypeRecord> {
    if (!payload.id) {
      throw createTransportError('VALIDATION_ERROR', 'Identifiant type produit manquant.', 400);
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des types de produits');
    }

    return this.desktopBridgeService.invoke<ProductTypeRecord>('update_product_type', {
      command: payload,
    });
  }

  async deleteProductType(id: number): Promise<void> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des types de produits');
    }

    await this.desktopBridgeService.invoke<void>('delete_product_type', { id });
  }

  private async toggleStatus(
    id: number,
    status: ProductRecord['status'],
    commandName: string,
  ): Promise<ProductRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des produits');
    }

    return this.desktopBridgeService.invoke<ProductRecord>(commandName, { id });
  }
}

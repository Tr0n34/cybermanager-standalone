import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import { ProductFilters, ProductRecord, ProductUpsertPayload } from '../models/product-record';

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

import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import {
  CustomerDetailsRecord,
  CustomerFilters,
  CustomerRecord,
  CustomerUpsertPayload,
} from '../models/customer-record';

@Injectable({ providedIn: 'root' })
export class CustomersDesktopService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async search(filters: CustomerFilters): Promise<CustomerRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des clients');
    }

    return this.desktopBridgeService.invoke<CustomerRecord[]>('search_customers', {
      query: {
        term: filters.term?.trim() || null,
        customerType: filters.customerType || null,
      },
    });
  }

  async getDetails(id: number): Promise<CustomerDetailsRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des clients');
    }

    return this.desktopBridgeService.invoke<CustomerDetailsRecord>('get_customer_details', { id });
  }

  async create(payload: CustomerUpsertPayload): Promise<CustomerDetailsRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des clients');
    }

    return this.desktopBridgeService.invoke<CustomerDetailsRecord>('create_customer', {
      command: payload,
    });
  }

  async update(payload: CustomerUpsertPayload): Promise<CustomerDetailsRecord> {
    if (!payload.id) {
      throw createTransportError('VALIDATION_ERROR', 'Identifiant client manquant.', 400);
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des clients');
    }

    return this.desktopBridgeService.invoke<CustomerDetailsRecord>('update_customer', {
      command: payload,
    });
  }
}

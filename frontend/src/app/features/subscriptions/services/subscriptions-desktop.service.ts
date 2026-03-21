import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import {
  SubscriptionOfferFilters,
  SubscriptionOfferRecord,
  SubscriptionOfferUpsertPayload,
} from '../models/subscription-offer-record';

@Injectable({ providedIn: 'root' })
export class SubscriptionsDesktopService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async search(filters: SubscriptionOfferFilters): Promise<SubscriptionOfferRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    return this.desktopBridgeService.invoke<SubscriptionOfferRecord[]>('search_subscription_offers', {
      query: {
        term: filters.term?.trim() || null,
        status: filters.status || null,
      },
    });
  }

  async getDetails(id: number): Promise<SubscriptionOfferRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    return this.desktopBridgeService.invoke<SubscriptionOfferRecord>('get_subscription_offer_details', {
      id,
    });
  }

  async create(payload: SubscriptionOfferUpsertPayload): Promise<SubscriptionOfferRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    return this.desktopBridgeService.invoke<SubscriptionOfferRecord>('create_subscription_offer', {
      command: payload,
    });
  }

  async update(payload: SubscriptionOfferUpsertPayload): Promise<SubscriptionOfferRecord> {
    if (!payload.id) {
      throw createTransportError(
        'VALIDATION_ERROR',
        "Identifiant d'offre d'abonnement manquant.",
        400,
      );
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    return this.desktopBridgeService.invoke<SubscriptionOfferRecord>('update_subscription_offer', {
      command: payload,
    });
  }

  async enable(id: number): Promise<SubscriptionOfferRecord> {
    return this.toggleStatus(id, 'ACTIVE', 'enable_subscription_offer');
  }

  async disable(id: number): Promise<SubscriptionOfferRecord> {
    return this.toggleStatus(id, 'DISABLED', 'disable_subscription_offer');
  }

  async delete(id: number): Promise<void> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    await this.desktopBridgeService.invoke<void>('delete_subscription_offer', { id });
  }

  private async toggleStatus(
    id: number,
    status: SubscriptionOfferRecord['status'],
    commandName: string,
  ): Promise<SubscriptionOfferRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("la gestion des abonnements");
    }

    return this.desktopBridgeService.invoke<SubscriptionOfferRecord>(commandName, { id });
  }
}

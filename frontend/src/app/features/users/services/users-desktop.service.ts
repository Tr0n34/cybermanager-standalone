import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import { UserFilters, UserRecord, UserUpsertPayload } from '../models/user-record';

@Injectable({ providedIn: 'root' })
export class UsersDesktopService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async search(filters: UserFilters): Promise<UserRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    return this.desktopBridgeService.invoke<UserRecord[]>('search_users', {
      query: {
        term: filters.term?.trim() || null,
        status: filters.status || null,
      },
    });
  }

  async getDetails(id: number): Promise<UserRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    return this.desktopBridgeService.invoke<UserRecord>('get_user_details', { id });
  }

  async create(payload: UserUpsertPayload): Promise<UserRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    return this.desktopBridgeService.invoke<UserRecord>('create_user', {
      command: payload,
    });
  }

  async update(payload: UserUpsertPayload): Promise<UserRecord> {
    if (!payload.id) {
      throw createTransportError('VALIDATION_ERROR', 'Identifiant utilisateur manquant.', 400);
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    return this.desktopBridgeService.invoke<UserRecord>('update_user', {
      command: payload,
    });
  }

  async enable(id: number): Promise<UserRecord> {
    return this.toggleStatus(id, 'ACTIVE', 'enable_user');
  }

  async disable(id: number): Promise<UserRecord> {
    return this.toggleStatus(id, 'DISABLED', 'disable_user');
  }

  async delete(id: number): Promise<void> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    await this.desktopBridgeService.invoke<void>('delete_user', { id });
  }

  private async toggleStatus(
    id: number,
    status: UserRecord['status'],
    commandName: string,
  ): Promise<UserRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des utilisateurs');
    }

    return this.desktopBridgeService.invoke<UserRecord>(commandName, { id });
  }
}

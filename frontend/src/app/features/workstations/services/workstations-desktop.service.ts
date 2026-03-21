import { Injectable } from '@angular/core';

import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import {
  createDesktopBackendUnavailableError,
  createTransportError,
} from '../../../core/services/transport-error';
import {
  WorkstationFilters,
  WorkstationRecord,
  WorkstationUpsertPayload,
} from '../models/workstation-record';

@Injectable({ providedIn: 'root' })
export class WorkstationsDesktopService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async search(filters: WorkstationFilters): Promise<WorkstationRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des postes');
    }

    return this.desktopBridgeService.invoke<WorkstationRecord[]>('search_workstations', {
      query: { term: filters.term?.trim() || null },
    });
  }

  async getDetails(id: number): Promise<WorkstationRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des postes');
    }

    return this.desktopBridgeService.invoke<WorkstationRecord>('get_workstation_details', { id });
  }

  async create(payload: WorkstationUpsertPayload): Promise<WorkstationRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des postes');
    }

    return this.desktopBridgeService.invoke<WorkstationRecord>('create_workstation', { command: payload });
  }

  async update(payload: WorkstationUpsertPayload): Promise<WorkstationRecord> {
    if (!payload.id) {
      throw createTransportError('VALIDATION_ERROR', 'Identifiant poste manquant.', 400);
    }

    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des postes');
    }

    return this.desktopBridgeService.invoke<WorkstationRecord>('update_workstation', { command: payload });
  }
}

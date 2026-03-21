import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { SessionRecord } from '../models/session-record';

@Injectable({ providedIn: 'root' })
export class SessionsDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async current(term?: string): Promise<SessionRecord[]> {
    this.logger.debug('sessions', 'Chargement des sessions en cours', { term });
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord[]>('search_current_sessions', {
      query: { term: term || null },
    });
  }

  async day(term?: string): Promise<SessionRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord[]>('search_day_sessions', {
      query: { term: term || null },
    });
  }

  async start(customerName: string, customerType: string): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('start_session', {
      command: { customerName, customerType },
    });
  }

  async pause(id: number): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('pause_session', { id });
  }

  async resume(id: number): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('resume_session', { id });
  }

  async stop(id: number): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('stop_session', { id });
  }

  async pay(id: number): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('pay_session', { id });
  }

  async delete(id: number): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('delete_session', { id });
  }

  async updateComment(id: number, comment: string): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('update_session_comment', {
      command: { id, comment },
    });
  }

  async updateWorkstation(id: number, workstationId: number | null): Promise<SessionRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des sessions');
    }
    return this.desktopBridgeService.invoke<SessionRecord>('update_session_workstation', {
      command: { id, workstationId },
    });
  }
}

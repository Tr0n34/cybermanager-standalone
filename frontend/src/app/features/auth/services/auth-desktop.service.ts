import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { AuthSession, LoginPayload } from '../models/auth-session';

@Injectable({ providedIn: 'root' })
export class AuthDesktopService {
  private cachedSession: AuthSession | null = null;

  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async getState(): Promise<AuthSession> {
    this.logger.debug('auth', 'Chargement de la session courante');
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("l'authentification");
    }
    return this.remember(await this.desktopBridgeService.invoke<AuthSession>('get_auth_state'));
  }

  async login(payload: LoginPayload): Promise<AuthSession> {
    this.logger.info('auth', 'Tentative de connexion', { username: payload.username });
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la connexion');
    }
    return this.remember(await this.desktopBridgeService.invoke<AuthSession>('login', { command: payload }));
  }

  async logout(): Promise<AuthSession> {
    this.logger.info('auth', 'Deconnexion de la session courante');
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la deconnexion');
    }
    return this.remember(await this.desktopBridgeService.invoke<AuthSession>('logout'));
  }

  currentSnapshot(): AuthSession | null {
    return this.cachedSession ? structuredClone(this.cachedSession) : null;
  }

  private remember(session: AuthSession): AuthSession {
    this.cachedSession = structuredClone(session);
    return structuredClone(session);
  }
}

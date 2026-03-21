import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { CompanyProfile } from '../models/company-profile';

@Injectable({ providedIn: 'root' })
export class CompanyDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async get(): Promise<CompanyProfile> {
    this.logger.debug('company', 'Chargement du profil entreprise');
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la configuration societe');
    }
    return this.desktopBridgeService.invoke<CompanyProfile>('get_company_profile');
  }

  async save(profile: CompanyProfile): Promise<CompanyProfile> {
    this.logger.info('company', 'Sauvegarde du profil entreprise', profile);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la configuration societe');
    }
    return this.desktopBridgeService.invoke<CompanyProfile>('upsert_company_profile', {
      command: profile,
    });
  }
}

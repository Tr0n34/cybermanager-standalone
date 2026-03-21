import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { ReportingCustomerDetailRecord, ReportingCustomerRecord } from '../models/reporting-record';

@Injectable({ providedIn: 'root' })
export class ReportingDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async search(filters: {
    startDate?: string;
    endDate?: string;
    term?: string;
  }): Promise<ReportingCustomerRecord[]> {
    this.logger.debug('reporting', 'Recherche historique', filters);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("l'historique");
    }
    return this.desktopBridgeService.invoke<ReportingCustomerRecord[]>('search_reporting_customers', {
      query: filters,
    });
  }

  async getDetails(
    customerId: number,
    startDate?: string,
    endDate?: string,
  ): Promise<ReportingCustomerDetailRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("l'historique");
    }
    return this.desktopBridgeService.invoke<ReportingCustomerDetailRecord>('get_reporting_customer_detail', {
      customerId,
      startDate: startDate || null,
      endDate: endDate || null,
    });
  }
}

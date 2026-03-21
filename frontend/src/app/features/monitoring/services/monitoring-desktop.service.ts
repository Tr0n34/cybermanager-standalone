import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { MonitoringCustomerDetailRecord, MonitoringCustomerRecord } from '../models/monitoring-record';

@Injectable({ providedIn: 'root' })
export class MonitoringDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async search(filters: { term?: string; startDate?: string; endDate?: string }): Promise<MonitoringCustomerRecord[]> {
    this.logger.debug('monitoring', 'Chargement du suivi operationnel', filters);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('le suivi');
    }
    return this.desktopBridgeService.invoke<MonitoringCustomerRecord[]>('search_monitoring_customers', {
      query: {
        term: filters.term || null,
        startDate: filters.startDate || null,
        endDate: filters.endDate || null,
      },
    });
  }

  async getDetails(
    customerId: number,
    customerName: string,
    startDate?: string,
    endDate?: string,
  ): Promise<MonitoringCustomerDetailRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('le suivi');
    }
    return this.desktopBridgeService.invoke<MonitoringCustomerDetailRecord>('get_monitoring_customer_detail', {
      customerId,
      customerName,
      startDate: startDate || null,
      endDate: endDate || null,
    });
  }
}

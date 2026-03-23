import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { DebtRecord, PricingRuleRecord, SaleRecord } from '../models/sales-record';

@Injectable({ providedIn: 'root' })
export class SalesDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async searchSales(filters: { date?: string; term?: string; saleType?: string }): Promise<SaleRecord[]> {
    this.logger.debug('sales', 'Recherche des ventes du jour', filters);
    if (!this.desktopBridgeService.isTauriAvailable) {
      return [];
    }
    return this.desktopBridgeService.invoke<SaleRecord[]>('search_sales_of_day', {
      query: filters,
    });
  }

  async createSale(payload: {
    sessionId?: number | null;
    customerName: string;
    saleType: string;
    label: string;
    quantity: number;
    amountCents: number;
    createDebt: boolean;
  }): Promise<SaleRecord> {
    this.logger.info('sales', 'Creation d une vente', payload);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des ventes');
    }
    return this.desktopBridgeService.invoke<SaleRecord>('create_sale', { command: payload });
  }

  async getPricing(): Promise<PricingRuleRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des tarifs de connexion');
    }
    return this.desktopBridgeService.invoke<PricingRuleRecord[]>('get_connection_pricing');
  }

  async replacePricing(rules: PricingRuleRecord[]): Promise<PricingRuleRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des tarifs de connexion');
    }
    return this.desktopBridgeService.invoke<PricingRuleRecord[]>('replace_connection_pricing', {
      command: { rules },
    });
  }

  async searchDebts(term?: string): Promise<DebtRecord[]> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des dettes');
    }
    return this.desktopBridgeService.invoke<DebtRecord[]>('search_open_debts', {
      query: { term: term || null },
    });
  }

  async settleDebt(debtId: number): Promise<DebtRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des dettes');
    }
    return this.desktopBridgeService.invoke<DebtRecord>('settle_debt', { debtId });
  }

  async toggleSaleDebt(saleId: number, createDebt: boolean): Promise<SaleRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des ventes');
    }
    return this.desktopBridgeService.invoke<SaleRecord>('toggle_sale_debt', {
      command: { saleId, createDebt },
    });
  }

  async deleteSale(saleId: number): Promise<SaleRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des ventes');
    }
    return this.desktopBridgeService.invoke<SaleRecord>('delete_sale', {
      command: { saleId },
    });
  }

  async mergeSaleLines(sourceSaleId: number, targetSaleId: number): Promise<SaleRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des ventes');
    }
    return this.desktopBridgeService.invoke<SaleRecord>('merge_sale_lines', {
      command: { sourceSaleId, targetSaleId },
    });
  }
}

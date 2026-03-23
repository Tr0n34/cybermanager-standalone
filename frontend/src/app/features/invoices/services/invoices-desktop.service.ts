import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import {
  InvoiceDetailRecord,
  InvoiceDraftLineRecord,
  InvoiceFilters,
  InvoiceIssuerRecord,
  InvoiceRecipientRecord,
  InvoiceSummaryPageRecord,
  InvoiceSummaryRecord,
} from '../models/invoice-record';

@Injectable({ providedIn: 'root' })
export class InvoicesDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async search(filters: InvoiceFilters): Promise<InvoiceSummaryPageRecord> {
    this.logger.debug('invoices', 'Recherche des factures', filters);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }

    const query = {
      number: filters.number?.trim() || null,
      customer: filters.customer?.trim() || null,
      status: filters.status?.trim() || null,
      startDate: filters.startDate?.trim() || null,
      endDate: filters.endDate?.trim() || null,
      page: filters.page ?? 1,
      pageSize: filters.pageSize ?? 10,
    };

    return this.desktopBridgeService.invoke<InvoiceSummaryPageRecord>('search_invoices', {
      query,
    });
  }

  async getDetails(id: number): Promise<InvoiceDetailRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }
    return this.desktopBridgeService.invoke<InvoiceDetailRecord>('get_invoice_detail', { id });
  }

  async createManual(
    customerName: string,
    issuer: InvoiceIssuerRecord,
    recipient: InvoiceRecipientRecord,
    lines: readonly InvoiceDraftLineRecord[],
  ): Promise<InvoiceDetailRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }
    return this.desktopBridgeService.invoke<InvoiceDetailRecord>('create_manual_invoice', {
      command: {
        customerName,
        issuerLegalName: issuer.legalName,
        issuerRegistrationNumber: issuer.registrationNumber,
        issuerTaxIdentifier: issuer.taxIdentifier,
        issuerAddress: issuer.address,
        issuerPhone: issuer.phone,
        issuerEmail: issuer.email,
        recipientName: recipient.name,
        recipientEmail: recipient.email,
        recipientAddress: recipient.address,
        lines: lines.map((line) => ({
          label: line.label,
          quantity: line.quantity,
          unitPriceHtCents: line.unitPriceHtCents,
          vatRatePercent: line.vatRatePercent,
        })),
      },
    });
  }

  async cancel(id: number): Promise<InvoiceDetailRecord> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }
    return this.desktopBridgeService.invoke<InvoiceDetailRecord>('cancel_invoice', { id });
  }

  async delete(id: number): Promise<void> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }
    await this.desktopBridgeService.invoke<void>('delete_invoice', { id });
  }

  async reissuePdf(id: number): Promise<string> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError('la gestion des factures');
    }
    return this.desktopBridgeService.invoke<string>('reissue_invoice_pdf', { id });
  }
}

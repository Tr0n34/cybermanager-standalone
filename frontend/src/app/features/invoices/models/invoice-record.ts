export interface InvoiceSummaryRecord {
  id: number;
  number: string;
  customerName: string;
  status: string;
  issuedAt: string;
  totalCents: number;
  pdfStatus: string;
}

export interface InvoiceDetailRecord extends InvoiceSummaryRecord {
  issuer: InvoiceIssuerRecord;
  recipient: InvoiceRecipientRecord;
  totalHtCents: number;
  totalVatCents: number;
  lines: InvoiceLineRecord[];
}

export interface InvoiceLineRecord {
  label: string;
  quantity: number;
  unitPriceHtCents: number;
  vatRatePercent: number;
  vatCents: number;
  totalHtCents: number;
  totalCents: number;
}

export interface InvoiceIssuerRecord {
  legalName: string;
  registrationNumber: string;
  taxIdentifier: string;
  address: string;
  phone: string;
  email: string;
}

export interface InvoiceRecipientRecord {
  name: string;
  email: string;
  address: string;
}

export interface InvoiceDraftLineRecord {
  id: number;
  sourceKind: 'PRODUCT' | 'SUBSCRIPTION' | 'CONNECTION';
  sourceId: number | null;
  label: string;
  quantity: number;
  unitPriceHtCents: number;
  vatRatePercent: number;
}

export interface InvoiceCatalogItemRecord {
  kind: InvoiceDraftLineRecord['sourceKind'];
  id: number;
  label: string;
  unitPriceHtCents: number;
  vatRatePercent: number;
}

export interface InvoiceFilters {
  number?: string;
  customer?: string;
  status?: string;
  startDate?: string;
  endDate?: string;
  page?: number;
  pageSize?: number;
}

export interface InvoiceSummaryPageRecord {
  items: InvoiceSummaryRecord[];
  total: number;
  page: number;
  pageSize: number;
}

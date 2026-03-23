export interface SaleRecord {
  id: number;
  sessionId?: number | null;
  customerName: string;
  saleType: string;
  label: string;
  quantity: number;
  amountCents: number;
  createdAt: string;
  debtCreated: boolean;
}

export interface PricingRuleRecord {
  id: number;
  hours: number;
  minutes: number;
  durationMinutes: number;
  priceCents: number;
  vatRatePercent: number;
}

export interface DebtRecord {
  id: number;
  saleId?: number | null;
  sessionId?: number | null;
  customerName: string;
  label: string;
  amountCents: number;
  createdAt: string;
  status: string;
}

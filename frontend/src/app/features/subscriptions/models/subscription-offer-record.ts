export interface SubscriptionOfferRecord {
  id: number;
  name: string;
  priceCents: number;
  includedMinutes: number;
  status: 'ACTIVE' | 'DISABLED';
}

export interface SubscriptionOfferFilters {
  term?: string;
  status?: SubscriptionOfferRecord['status'] | '';
}

export interface SubscriptionOfferUpsertPayload {
  id?: number;
  name: string;
  priceCents: number;
  includedMinutes: number;
}

export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

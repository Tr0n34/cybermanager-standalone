export interface CustomerRecord {
  id: number;
  fullName: string;
  email?: string | null;
  phone?: string | null;
  customerType: 'WALK_IN' | 'SUBSCRIBER';
  status: 'ACTIVE' | 'ARCHIVED';
  remainingMinutes: number;
  openDebtCents: number;
}

export interface CustomerDetailsRecord extends CustomerRecord {
  purchaseHistory: CustomerHistoryRecord[];
  openDebts: CustomerDebtRecord[];
  sessionComments: CustomerSessionCommentRecord[];
}

export interface CustomerHistoryRecord {
  label: string;
  amountCents: number;
  occurredAt: string;
}

export interface CustomerDebtRecord {
  label: string;
  amountCents: number;
  occurredAt: string;
}

export interface CustomerSessionCommentRecord {
  occurredAt: string;
  comment: string;
}

export interface CustomerFilters {
  term?: string;
  customerType?: CustomerRecord['customerType'] | '';
}

export interface CustomerUpsertPayload {
  id?: number;
  fullName: string;
  email?: string | null;
  phone?: string | null;
  customerType: CustomerRecord['customerType'];
  subscriptionOfferId?: number | null;
}

export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

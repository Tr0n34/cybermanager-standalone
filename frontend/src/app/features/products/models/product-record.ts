export interface ProductRecord {
  id: number;
  name: string;
  category: string;
  priceCents: number;
  status: 'ACTIVE' | 'DISABLED';
}

export interface ProductFilters {
  term?: string;
  category?: string;
  status?: ProductRecord['status'] | '';
}

export interface ProductUpsertPayload {
  id?: number;
  name: string;
  category: string;
  priceCents: number;
}

export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

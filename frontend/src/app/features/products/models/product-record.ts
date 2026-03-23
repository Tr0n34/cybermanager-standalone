export interface ProductRecord {
  id: number;
  name: string;
  category: string;
  productTypeId: number;
  productTypeName: string;
  vatRatePercent: number;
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
  productTypeId: number;
  priceCents: number;
}

export interface ProductTypeRecord {
  id: number;
  name: string;
  vatRatePercent: number;
}

export interface ProductTypeUpsertPayload {
  id?: number;
  name: string;
  vatRatePercent: number;
}

export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

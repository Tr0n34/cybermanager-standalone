export interface WorkstationRecord {
  id: number;
  name: string;
}

export interface WorkstationFilters {
  term?: string;
}

export interface WorkstationUpsertPayload {
  id?: number;
  name: string;
}

export interface TransportError {
  code: string;
  message: string;
  status: number;
  timestamp: string;
}

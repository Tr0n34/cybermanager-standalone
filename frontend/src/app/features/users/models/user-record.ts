export interface UserRecord {
  readonly id: number;
  readonly fullName: string;
  readonly email: string;
  readonly roles: readonly string[];
  readonly status: 'ACTIVE' | 'DISABLED';
}

export interface UserFilters {
  readonly term?: string;
  readonly status?: UserRecord['status'] | '';
}

export interface UserUpsertPayload {
  readonly id?: number;
  readonly fullName: string;
  readonly email: string;
  readonly roles: string[];
}

export interface TransportError {
  readonly code: string;
  readonly message: string;
  readonly status: number;
  readonly timestamp: string;
}

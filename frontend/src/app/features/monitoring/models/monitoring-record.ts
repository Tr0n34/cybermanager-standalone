export interface MonitoringCustomerRecord {
  id: number;
  name: string;
  customerType: string;
  remainingMinutes: number;
  consumedMinutes: number;
  purchasesTotalCents: number;
  debtTotalCents: number;
  collectedTotalCents: number;
  state: string;
}

export interface MonitoringCustomerDetailRecord {
  sales: MonitoringSaleEventRecord[];
  sessions: MonitoringSessionDetailRecord[];
  totalCollectedCents: number;
  totalDebtCreatedCents: number;
}

export interface MonitoringSaleEventRecord {
  label: string;
  quantity: number;
  priceCents: number;
  createdAt: string;
  debtLinked: boolean;
}

export interface MonitoringSessionDetailRecord {
  startedAt: string;
  stoppedAt: string;
  label: string;
  comment: string;
  sales: MonitoringSaleEventRecord[];
}

export type MonitoringSessionEventRecord = MonitoringSessionDetailRecord;

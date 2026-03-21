import { MonitoringSaleEventRecord, MonitoringSessionEventRecord } from '../../monitoring/models/monitoring-record';

export interface ReportingCustomerRecord {
  id: number;
  name: string;
  customerType: string;
  totalMinutes: number;
  salesTotalCents: number;
  debtTotalCents: number;
  collectedTotalCents: number;
  state: string;
}

export interface ReportingCustomerDetailRecord {
  sales: MonitoringSaleEventRecord[];
  sessions: MonitoringSessionEventRecord[];
  totalCollectedCents: number;
  totalDebtCreatedCents: number;
}

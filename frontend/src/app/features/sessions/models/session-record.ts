export interface SessionRecord {
  id: number;
  customerName: string;
  customerEmail?: string | null;
  customerPhone?: string | null;
  customerType: string;
  workstationId: number | null;
  workstationName: string | null;
  comment: string;
  state: string;
  creditMinutes: number;
  amountDueCents: number;
  consumedSeconds: number;
  consumedMinutes: number;
  startedAt: string;
  endedAt: string | null;
  paused: boolean;
}

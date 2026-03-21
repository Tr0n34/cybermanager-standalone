export interface WorkstationOccupancyRecord {
  workstationId: number;
  workstationName: string;
  occupiedSeconds: number;
  occupiedHours: number;
  occupancyRatePercent: number;
}

export interface OccupancySummaryRecord {
  startDate: string;
  endDate: string;
  daysCount: number;
  openHoursPerDay: number;
  totalOccupiedSeconds: number;
  totalOccupiedHours: number;
  totalOccupancyRatePercent: number;
  items: WorkstationOccupancyRecord[];
}

export interface OccupancyFilters {
  startDate?: string;
  endDate?: string;
  openHoursPerDay?: number;
}

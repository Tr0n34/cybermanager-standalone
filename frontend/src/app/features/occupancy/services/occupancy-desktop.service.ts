import { Injectable } from '@angular/core';

import { FrontendLoggerService } from '../../../core/services/frontend-logger.service';
import { DesktopBridgeService } from '../../../core/services/desktop-bridge.service';
import { createDesktopBackendUnavailableError } from '../../../core/services/transport-error';
import { OccupancyFilters, OccupancySummaryRecord } from '../models/occupancy-record';

@Injectable({ providedIn: 'root' })
export class OccupancyDesktopService {
  constructor(
    private readonly desktopBridgeService: DesktopBridgeService,
    private readonly logger: FrontendLoggerService,
  ) {}

  async search(filters: OccupancyFilters): Promise<OccupancySummaryRecord> {
    this.logger.debug('occupancy', "Recherche des statistiques d'occupation", filters);
    if (!this.desktopBridgeService.isTauriAvailable) {
      throw createDesktopBackendUnavailableError("les statistiques d'occupation");
    }

    return this.desktopBridgeService.invoke<OccupancySummaryRecord>('search_workstation_occupancy', {
      query: {
        startDate: filters.startDate?.trim() || null,
        endDate: filters.endDate?.trim() || null,
        openHoursPerDay: Number(filters.openHoursPerDay || 0),
      },
    });
  }
}

import { Injectable } from '@angular/core';

import { bootstrapFallback } from '../data/bootstrap-fallback';
import { BootstrapState } from '../models/bootstrap-state';
import { DesktopBridgeService } from './desktop-bridge.service';

@Injectable({ providedIn: 'root' })
export class BootstrapService {
  constructor(private readonly desktopBridgeService: DesktopBridgeService) {}

  async load(): Promise<BootstrapState> {
    if (!this.desktopBridgeService.isTauriAvailable) {
      return bootstrapFallback;
    }

    try {
      return await this.desktopBridgeService.invoke<BootstrapState>('get_bootstrap_state');
    } catch {
      return {
        ...bootstrapFallback,
        tauriAvailable: true,
      };
    }
  }
}

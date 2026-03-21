import { Injectable } from '@angular/core';

declare global {
  interface Window {
    __TAURI__?: object;
    __TAURI_INTERNALS__?: object;
  }
}

@Injectable({ providedIn: 'root' })
export class DesktopBridgeService {
  get isTauriAvailable(): boolean {
    return (
      typeof window !== 'undefined' &&
      (typeof window.__TAURI_INTERNALS__ !== 'undefined' || typeof window.__TAURI__ !== 'undefined')
    );
  }

  async invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    const tauriCore = await import('@tauri-apps/api/core');
    return tauriCore.invoke<T>(command, args);
  }
}

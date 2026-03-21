import { Injectable } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class FrontendLoggerService {
  debug(scope: string, message: string, context?: unknown): void {
    console.debug(`[${scope}] ${message}`, this.sanitize(context));
  }

  info(scope: string, message: string, context?: unknown): void {
    console.info(`[${scope}] ${message}`, this.sanitize(context));
  }

  error(scope: string, message: string, context?: unknown): void {
    console.error(`[${scope}] ${message}`, this.sanitize(context));
  }

  private sanitize(context: unknown): unknown {
    if (!context || typeof context !== 'object') {
      return context;
    }

    return JSON.parse(
      JSON.stringify(context, (key, value) => {
        if (['password', 'token', 'authorization', 'cookie'].includes(key.toLowerCase())) {
          return '***';
        }
        return value;
      }),
    );
  }
}

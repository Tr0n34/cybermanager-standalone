import { inject } from '@angular/core';
import { CanActivateChildFn, CanActivateFn, Router, UrlTree } from '@angular/router';

import { AuthDesktopService } from '../../features/auth/services/auth-desktop.service';

async function resolveAuthenticatedUrlTree(redirectTo?: string): Promise<true | UrlTree> {
  const authDesktopService = inject(AuthDesktopService);
  const router = inject(Router);
  const session = await authDesktopService.getState();

  return session.authenticated
    ? true
    : router.createUrlTree(['/auth'], {
        queryParams: redirectTo ? { redirectTo } : undefined,
      });
}

export const authenticatedGuard: CanActivateFn = async (_route, state) =>
  resolveAuthenticatedUrlTree(state.url);

export const authenticatedChildGuard: CanActivateChildFn = async (_route, state) =>
  resolveAuthenticatedUrlTree(state.url);

export const guestOnlyGuard: CanActivateFn = async () => {
  const authDesktopService = inject(AuthDesktopService);
  const router = inject(Router);
  const session = await authDesktopService.getState();

  return session.authenticated ? router.createUrlTree(['/sessions']) : true;
};

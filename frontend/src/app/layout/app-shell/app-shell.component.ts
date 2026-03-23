import { Component, inject, signal } from '@angular/core';
import { NavigationEnd, Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthDesktopService } from '../../features/auth/services/auth-desktop.service';
import { NavigationGroup } from '../../shared/models/navigation-link';

@Component({
  selector: 'app-shell',
  imports: [RouterLink, RouterLinkActive, RouterOutlet],
  templateUrl: './app-shell.component.html',
  styleUrl: './app-shell.component.css',
})
export class AppShellComponent {
  private readonly authDesktopService = inject(AuthDesktopService);
  private readonly router = inject(Router);

  protected readonly navigationGroups: readonly NavigationGroup[] = [
    {
      label: 'Tableau de bord',
      route: '/dashboard',
      links: [
        { label: 'Session', route: '/sessions' },
        { label: 'Suivi', route: '/monitoring' },
      ],
    },
    {
      label: 'Gestion des tarifs',
      links: [
        { label: 'Produits', route: '/products' },
        { label: 'Types de produits', route: '/product-types' },
        { label: 'Abonnements', route: '/subscriptions' },
        { label: 'Tarifs de connexion', route: '/sales' },
      ],
    },
    {
      label: 'Administration',
      links: [
        { label: 'Societe', route: '/company' },
        { label: 'Factures', route: '/invoices' },
        { label: 'Occupation', route: '/occupancy' },
        { label: 'Postes', route: '/workstations' },
        { label: 'Clients', route: '/customers' },
        { label: 'Utilisateurs', route: '/users' },
      ],
    },
  ];

  protected readonly openGroups = signal<Record<string, boolean>>(this.buildInitialOpenGroups());

  constructor() {
    this.router.events.subscribe((event) => {
      if (event instanceof NavigationEnd) {
        this.expandGroupForRoute(event.urlAfterRedirects);
      }
    });
  }

  protected isGroupOpen(groupLabel: string): boolean {
    return this.openGroups()[groupLabel] ?? false;
  }

  protected toggleGroup(groupLabel: string): void {
    this.openGroups.update((current) => ({
      ...current,
      [groupLabel]: !current[groupLabel],
    }));
  }

  protected async logout(): Promise<void> {
    await this.authDesktopService.logout();
    await this.router.navigate(['/auth']);
  }

  private buildInitialOpenGroups(): Record<string, boolean> {
    const currentUrl = this.router.url || '/sessions';
    return this.navigationGroups.reduce<Record<string, boolean>>((state, group) => {
      state[group.label] = this.groupContainsRoute(group, currentUrl);
      return state;
    }, {});
  }

  private expandGroupForRoute(url: string): void {
    const matchingGroup = this.navigationGroups.find((group) => this.groupContainsRoute(group, url));
    if (!matchingGroup) {
      return;
    }

    this.openGroups.update((current) => ({
      ...current,
      [matchingGroup.label]: true,
    }));
  }

  private groupContainsRoute(group: NavigationGroup, url: string): boolean {
    return group.route === url || group.links.some((link) => link.route === url);
  }
}

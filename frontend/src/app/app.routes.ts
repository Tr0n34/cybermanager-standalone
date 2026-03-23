import { Routes } from '@angular/router';

import { authenticatedChildGuard, authenticatedGuard, guestOnlyGuard } from './core/guards/auth.guards';
import { AppShellComponent } from './layout/app-shell/app-shell.component';

export const routes: Routes = [
  {
    path: 'auth',
    canActivate: [guestOnlyGuard],
    loadComponent: () =>
      import('./features/auth/pages/auth-page/auth-page.component').then(
        (module) => module.AuthPageComponent,
      ),
  },
  {
    path: '',
    component: AppShellComponent,
    canActivate: [authenticatedGuard],
    canActivateChild: [authenticatedChildGuard],
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'sessions' },
      {
        path: 'dashboard',
        loadComponent: () =>
          import('./features/dashboard/pages/dashboard-page/dashboard-page.component').then(
            (module) => module.DashboardPageComponent,
          ),
      },
      {
        path: 'users',
        loadComponent: () =>
          import('./features/users/pages/users-page/users-page.component').then(
            (module) => module.UsersPageComponent,
          ),
      },
      {
        path: 'products',
        loadComponent: () =>
          import('./features/products/pages/products-page/products-page.component').then(
            (module) => module.ProductsPageComponent,
          ),
      },
      {
        path: 'product-types',
        loadComponent: () =>
          import('./features/products/pages/product-types-page/product-types-page.component').then(
            (module) => module.ProductTypesPageComponent,
          ),
      },
      {
        path: 'subscriptions',
        loadComponent: () =>
          import('./features/subscriptions/pages/subscriptions-page/subscriptions-page.component').then(
            (module) => module.SubscriptionsPageComponent,
          ),
      },
      {
        path: 'customers',
        loadComponent: () =>
          import('./features/customers/pages/customers-page/customers-page.component').then(
            (module) => module.CustomersPageComponent,
          ),
      },
      {
        path: 'sales',
        loadComponent: () =>
          import('./features/sales/pages/sales-page/sales-page.component').then(
            (module) => module.SalesPageComponent,
          ),
      },
      {
        path: 'ventes',
        loadComponent: () =>
          import('./features/sales/pages/daily-sales-page/daily-sales-page.component').then(
            (module) => module.DailySalesPageComponent,
          ),
      },
      {
        path: 'sessions',
        loadComponent: () =>
          import('./features/sessions/pages/sessions-page/sessions-page.component').then(
            (module) => module.SessionsPageComponent,
          ),
      },
      {
        path: 'monitoring',
        loadComponent: () =>
          import('./features/monitoring/pages/monitoring-page/monitoring-page.component').then(
            (module) => module.MonitoringPageComponent,
          ),
      },
      {
        path: 'reporting',
        loadComponent: () =>
          import('./features/reporting/pages/reporting-page/reporting-page.component').then(
            (module) => module.ReportingPageComponent,
          ),
      },
      {
        path: 'company',
        loadComponent: () =>
          import('./features/company/pages/company-page/company-page.component').then(
            (module) => module.CompanyPageComponent,
          ),
      },
      {
        path: 'invoices',
        loadComponent: () =>
          import('./features/invoices/pages/invoices-page/invoices-page.component').then(
            (module) => module.InvoicesPageComponent,
          ),
      },
      {
        path: 'occupancy',
        loadComponent: () =>
          import('./features/occupancy/pages/occupancy-page/occupancy-page.component').then(
            (module) => module.OccupancyPageComponent,
          ),
      },
      {
        path: 'workstations',
        loadComponent: () =>
          import('./features/workstations/pages/workstations-page/workstations-page.component').then(
            (module) => module.WorkstationsPageComponent,
          ),
      },
      { path: '**', redirectTo: 'sessions' },
    ],
  },
  { path: '**', redirectTo: '' },
];

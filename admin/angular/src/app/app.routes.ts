import { Routes } from '@angular/router';

import { staffGuard } from './core/staff.guard';

export const routes: Routes = [
  {
    path: 'login',
    loadComponent: () => import('./pages/login/login-page').then((m) => m.LoginPage),
  },
  {
    path: '',
    canActivate: [staffGuard],
    loadComponent: () => import('./shell/admin-shell').then((m) => m.AdminShell),
    children: [
      {
        path: '',
        pathMatch: 'full',
        redirectTo: 'industries',
      },
      {
        path: 'industries',
        loadComponent: () =>
          import('./pages/industries/industries-page').then((m) => m.IndustriesPage),
      },
      {
        path: 'categories',
        loadComponent: () =>
          import('./pages/categories/categories-page').then((m) => m.CategoriesPage),
      },
      {
        path: 'manufacturers',
        loadComponent: () =>
          import('./pages/manufacturers/manufacturers-page').then((m) => m.ManufacturersPage),
      },
      {
        path: 'users',
        loadComponent: () => import('./pages/users/users-page').then((m) => m.UsersPage),
      },
      {
        path: 'contact-requests',
        loadComponent: () =>
          import('./pages/contact-requests/contact-requests-page').then(
            (m) => m.ContactRequestsPage,
          ),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];

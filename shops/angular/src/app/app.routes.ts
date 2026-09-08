import { Routes } from '@angular/router';

import { authGuard } from './core/auth.guard';

export const routes: Routes = [
  {
    path: '',
    loadComponent: () => import('./shell/shop-shell').then((m) => m.ShopShell),
    children: [
      {
        path: '',
        loadComponent: () => import('./pages/home/home-page').then((m) => m.HomePage),
      },
      {
        path: 'equipment/:key',
        loadComponent: () =>
          import('./pages/equipment-detail/equipment-detail-page').then(
            (m) => m.EquipmentDetailPage,
          ),
      },
      {
        path: 'login',
        loadComponent: () => import('./pages/login/login-page').then((m) => m.LoginPage),
      },
      {
        path: 'register',
        loadComponent: () => import('./pages/register/register-page').then((m) => m.RegisterPage),
      },
      {
        path: 'contact',
        loadComponent: () => import('./pages/contact/contact-page').then((m) => m.ContactPage),
      },
      {
        path: 'about',
        loadComponent: () => import('./pages/about/about-page').then((m) => m.AboutPage),
      },
      {
        path: 'privacy',
        loadComponent: () => import('./pages/privacy/privacy-page').then((m) => m.PrivacyPage),
      },
      {
        path: 'my-equipment',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-equipment/my-equipment-page').then((m) => m.MyEquipmentPage),
      },
      {
        path: 'my-equipment/new',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-equipment/equipment-edit-page').then((m) => m.EquipmentEditPage),
      },
      {
        path: 'my-equipment/:id/edit',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-equipment/equipment-edit-page').then((m) => m.EquipmentEditPage),
      },
      {
        path: 'manufacturer',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/manufacturer/manufacturer-page').then((m) => m.ManufacturerPage),
      },
      {
        path: 'my-contacts',
        canActivate: [authGuard],
        loadComponent: () =>
          import('./pages/my-contacts/my-contacts-page').then((m) => m.MyContactsPage),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];

import { Routes } from '@angular/router';
import { authGuard } from './core/guards/auth.guard';

export const routes: Routes = [
  { path: '', redirectTo: '/dashboard', pathMatch: 'full' },
  {
    path: 'login',
    loadComponent: () => import('./features/auth/login.component').then(m => m.LoginComponent),
  },
  {
    path: 'register',
    loadComponent: () => import('./features/auth/register.component').then(m => m.RegisterComponent),
  },
  {
    path: 'dashboard',
    canActivate: [authGuard],
    loadComponent: () => import('./features/dashboard/dashboard.component').then(m => m.DashboardComponent),
  },
  {
    path: 'properties',
    canActivate: [authGuard],
    loadComponent: () => import('./features/properties/property-list.component').then(m => m.PropertyListComponent),
  },
  {
    path: 'properties/new',
    canActivate: [authGuard],
    loadComponent: () => import('./features/properties/property-form.component').then(m => m.PropertyFormComponent),
  },
  {
    path: 'contracts',
    canActivate: [authGuard],
    loadComponent: () => import('./features/contracts/contract-list.component').then(m => m.ContractListComponent),
  },
  {
    path: 'contracts/new',
    canActivate: [authGuard],
    loadComponent: () => import('./features/contracts/contract-form.component').then(m => m.ContractFormComponent),
  },
  {
    path: 'payments',
    canActivate: [authGuard],
    loadComponent: () => import('./features/payments/payment-list.component').then(m => m.PaymentListComponent),
  },
  {
    path: 'maintenance',
    canActivate: [authGuard],
    loadComponent: () => import('./features/maintenance/maintenance-list.component').then(m => m.MaintenanceListComponent),
  },
  {
    path: 'maintenance/new',
    canActivate: [authGuard],
    loadComponent: () => import('./features/maintenance/maintenance-form.component').then(m => m.MaintenanceFormComponent),
  },
  {
    path: 'analytics',
    canActivate: [authGuard],
    loadComponent: () => import('./features/analytics/analytics.component').then(m => m.AnalyticsComponent),
  },
  {
    path: 'messages',
    canActivate: [authGuard],
    loadComponent: () => import('./features/messages/messages.component').then(m => m.MessagesComponent),
  },
  { path: '**', redirectTo: '/dashboard' },
];

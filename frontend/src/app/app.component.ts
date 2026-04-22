import { Component } from '@angular/core';
import { RouterOutlet, RouterLink, RouterLinkActive } from '@angular/router';
import { CommonModule } from '@angular/common';
import { AuthService } from './core/services/auth.service';

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [CommonModule, RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <!-- Login/Register - bez sidebar-a -->
    @if (!auth.isLoggedIn()) {
      <router-outlet />
    }

    <!-- Authenticated layout -->
    @if (auth.isLoggedIn()) {
      <div class="layout">
        <!-- Sidebar -->
        <aside class="sidebar">
          <div class="sidebar-header">
            <span class="logo">🏠</span>
            <span class="brand">RentManager</span>
          </div>

          <nav class="sidebar-nav">
            <a routerLink="/dashboard" routerLinkActive="active">
              <span class="material-icons-outlined">dashboard</span>
              Početna
            </a>
            <a routerLink="/properties" routerLinkActive="active">
              <span class="material-icons-outlined">apartment</span>
              Nekretnine
            </a>
            <a routerLink="/contracts" routerLinkActive="active">
              <span class="material-icons-outlined">description</span>
              Ugovori
            </a>
            <a routerLink="/payments" routerLinkActive="active">
              <span class="material-icons-outlined">payments</span>
              Uplate
            </a>
            <a routerLink="/maintenance" routerLinkActive="active">
              <span class="material-icons-outlined">build</span>
              Kvarovi
            </a>
            <a routerLink="/messages" routerLinkActive="active">
              <span class="material-icons-outlined">chat</span>
              Poruke
            </a>
            @if (auth.isLandlord() || auth.isAdmin()) {
              <a routerLink="/analytics" routerLinkActive="active">
                <span class="material-icons-outlined">analytics</span>
                Analitika
              </a>
            }
          </nav>

          <div class="sidebar-footer">
            <div class="user-info">
              <div class="user-avatar">{{ userInitials() }}</div>
              <div class="user-details">
                <span class="user-name">{{ auth.user()?.first_name }} {{ auth.user()?.last_name }}</span>
                <span class="user-role">{{ auth.user()?.role }}</span>
              </div>
            </div>
            <button class="btn-logout" (click)="auth.logout()">
              <span class="material-icons-outlined">logout</span>
            </button>
          </div>
        </aside>

        <!-- Main content -->
        <main class="main-content">
          <router-outlet />
        </main>
      </div>
    }
  `,
  styles: [`
    .layout {
      display: flex;
      min-height: 100vh;
    }

    .sidebar {
      width: 250px;
      background: #1e293b;
      color: white;
      display: flex;
      flex-direction: column;
      position: fixed;
      top: 0;
      left: 0;
      bottom: 0;
      z-index: 100;
    }

    .sidebar-header {
      display: flex;
      align-items: center;
      gap: 0.75rem;
      padding: 1.25rem 1.5rem;
      border-bottom: 1px solid rgba(255,255,255,0.1);
    }

    .logo { font-size: 1.5rem; }

    .brand {
      font-size: 1.125rem;
      font-weight: 700;
    }

    .sidebar-nav {
      flex: 1;
      padding: 1rem 0;
    }

    .sidebar-nav a {
      display: flex;
      align-items: center;
      gap: 0.75rem;
      padding: 0.625rem 1.5rem;
      color: #94a3b8;
      text-decoration: none;
      font-size: 0.875rem;
      transition: all 0.15s;
    }

    .sidebar-nav a:hover {
      color: white;
      background: rgba(255,255,255,0.05);
      text-decoration: none;
    }

    .sidebar-nav a.active {
      color: white;
      background: rgba(37, 99, 235, 0.2);
      border-right: 3px solid #2563eb;
    }

    .sidebar-nav a .material-icons-outlined {
      font-size: 1.25rem;
    }

    .sidebar-footer {
      padding: 1rem 1.5rem;
      border-top: 1px solid rgba(255,255,255,0.1);
      display: flex;
      align-items: center;
      justify-content: space-between;
    }

    .user-info {
      display: flex;
      align-items: center;
      gap: 0.75rem;
    }

    .user-avatar {
      width: 32px;
      height: 32px;
      border-radius: 50%;
      background: #2563eb;
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: 0.75rem;
      font-weight: 600;
    }

    .user-details {
      display: flex;
      flex-direction: column;
    }

    .user-name {
      font-size: 0.8125rem;
      font-weight: 500;
    }

    .user-role {
      font-size: 0.6875rem;
      color: #94a3b8;
    }

    .btn-logout {
      background: none;
      border: none;
      color: #94a3b8;
      cursor: pointer;
      padding: 0.25rem;
      transition: color 0.15s;
    }

    .btn-logout:hover { color: #ef4444; }

    .main-content {
      flex: 1;
      margin-left: 250px;
      padding: 2rem;
    }
  `],
})
export class AppComponent {
  constructor(public auth: AuthService) {}

  userInitials(): string {
    const user = this.auth.user();
    if (!user) return '';
    return (user.first_name[0] + user.last_name[0]).toUpperCase();
  }
}

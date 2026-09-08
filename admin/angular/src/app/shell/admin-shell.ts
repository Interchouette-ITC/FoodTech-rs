import { Component, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthStore } from '../core/auth.store';

@Component({
  selector: 'ft-admin-shell',
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <div class="shell">
      <header class="top">
        <div class="ft-container bar">
          <a routerLink="/" class="brand">FoodTech Admin</a>
          <nav>
            <a routerLink="/industries" routerLinkActive="active">Industries</a>
            <a routerLink="/categories" routerLinkActive="active">Categories</a>
            <a routerLink="/manufacturers" routerLinkActive="active">Manufacturers</a>
            <a routerLink="/users" routerLinkActive="active">Users</a>
            <a routerLink="/contact-requests" routerLinkActive="active">Requests</a>
            <button type="button" class="ft-btn secondary" (click)="logout()">Log out</button>
          </nav>
        </div>
      </header>
      <main class="ft-container main">
        @if (auth.me(); as me) {
          <p class="who">Signed in as {{ me.email }} ({{ me.roles.join(', ') }})</p>
        }
        <router-outlet />
      </main>
    </div>
  `,
  styles: `
    .top {
      border-bottom: 1px solid var(--ft-line);
      background: rgba(238, 242, 244, 0.92);
      position: sticky;
      top: 0;
      z-index: 10;
    }
    .bar {
      display: flex;
      justify-content: space-between;
      gap: 1rem;
      align-items: center;
      padding: 0.85rem 0;
      flex-wrap: wrap;
    }
    .brand {
      font-family: var(--ft-display);
      font-weight: 600;
      font-size: 1.15rem;
    }
    nav {
      display: flex;
      flex-wrap: wrap;
      gap: 0.7rem;
      align-items: center;
    }
    nav a.active {
      color: var(--ft-accent);
      font-weight: 600;
    }
    .main {
      padding: 1.2rem 0 2.5rem;
    }
    .who {
      color: var(--ft-muted);
      font-size: 0.9rem;
      margin: 0 0 1rem;
    }
  `,
})
export class AdminShell {
  readonly auth = inject(AuthStore);
  private readonly router = inject(Router);

  logout(): void {
    this.auth.logout().subscribe({
      next: () => void this.router.navigateByUrl('/login'),
    });
  }
}

import { Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthStore } from '../core/auth.store';

@Component({
  selector: 'ft-shop-shell',
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <div class="shell">
      <header class="top">
        <div class="ft-container bar">
          <a routerLink="/" class="brand">FoodTech</a>
          <nav>
            <a routerLink="/" routerLinkActive="active" [routerLinkActiveOptions]="{ exact: true }"
              >Catalog</a
            >
            <a routerLink="/contact" routerLinkActive="active">Contact</a>
            @if (auth.isAuthenticated()) {
              <a routerLink="/my-equipment" routerLinkActive="active">My equipment</a>
              <button type="button" class="ft-btn secondary" (click)="logout()">Log out</button>
            } @else {
              <a routerLink="/login" routerLinkActive="active">Log in</a>
              <a routerLink="/register" class="ft-btn">Register</a>
            }
          </nav>
        </div>
      </header>
      <main class="ft-container main">
        <router-outlet />
      </main>
    </div>
  `,
  styles: `
    .shell {
      min-height: 100vh;
    }
    .top {
      border-bottom: 1px solid var(--ft-line);
      backdrop-filter: blur(10px);
      background: rgba(232, 238, 240, 0.86);
      position: sticky;
      top: 0;
      z-index: 10;
    }
    .bar {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 1rem;
      padding: 1rem 0;
    }
    .brand {
      font-family: var(--ft-display);
      font-size: 1.8rem;
      letter-spacing: 0.02em;
    }
    nav {
      display: flex;
      flex-wrap: wrap;
      gap: 0.85rem;
      align-items: center;
    }
    nav a.active {
      color: var(--ft-accent);
      font-weight: 600;
    }
    .main {
      padding: 1.5rem 0 3rem;
    }
  `,
})
export class ShopShell {
  readonly auth = inject(AuthStore);

  logout(): void {
    this.auth.logout().subscribe({
      error: () => this.auth.clearSession(),
    });
  }
}

import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router } from '@angular/router';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { AuthStore } from '../../core/auth.store';

@Component({
  selector: 'ft-login-page',
  imports: [FormsModule],
  template: `
    <section class="wrap">
      <h1>FoodTech Admin</h1>
      <p>Staff login (Admin, Moderator, or Manager).</p>
      <form (ngSubmit)="submit()">
        <label class="ft-field">
          <span>Email</span>
          <input type="email" [(ngModel)]="email" name="email" required />
        </label>
        <label class="ft-field">
          <span>Password</span>
          <input type="password" [(ngModel)]="password" name="password" required />
        </label>
        @if (error()) {
          <p class="ft-error">{{ error() }}</p>
        }
        <button class="ft-btn" type="submit" [disabled]="busy()">Sign in</button>
      </form>
    </section>
  `,
  styles: `
    .wrap {
      max-width: 24rem;
      margin: 4rem auto;
      padding: 0 1rem;
    }
    h1 {
      font-family: var(--ft-display);
      margin-bottom: 0.35rem;
    }
  `,
})
export class LoginPage {
  private readonly api = inject(FoodtechAdminApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);

  email = 'admin@foodtech.com';
  password = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api.login({ email: this.email, password: this.password }).subscribe({
      next: (token) => {
        this.auth.setSession(token.token);
        this.auth.ensureStaff().subscribe({
          next: (ok) => {
            this.busy.set(false);
            if (!ok) {
              this.auth.clearSession();
              this.error.set('Staff role required.');
              return;
            }
            void this.router.navigateByUrl('/industries');
          },
        });
      },
      error: () => {
        this.busy.set(false);
        this.error.set('Invalid credentials.');
      },
    });
  }
}

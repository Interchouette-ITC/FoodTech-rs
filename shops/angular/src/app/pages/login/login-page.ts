import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { AuthStore } from '../../core/auth.store';

@Component({
  selector: 'ft-login-page',
  imports: [FormsModule, RouterLink],
  template: `
    <h1>Log in</h1>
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
    <p><a routerLink="/register">Create an account</a></p>
  `,
  styles: `
    h1 {
      font-family: var(--ft-display);
      font-weight: 400;
    }
    form {
      max-width: 24rem;
    }
  `,
})
export class LoginPage {
  private readonly api = inject(FoodtechApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);

  email = '';
  password = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api.login({ email: this.email, password: this.password }).subscribe({
      next: (token) => {
        this.auth.setSession(token.token);
        this.auth.refreshMe().subscribe({
          next: () => {
            this.busy.set(false);
            void this.router.navigateByUrl('/my-equipment');
          },
          error: () => {
            this.busy.set(false);
            void this.router.navigateByUrl('/');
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

import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router } from '@angular/router';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { AuthStore } from '../../core/auth.store';
import { LangSwitch } from '../../i18n/lang-switch';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-login-page',
  imports: [FormsModule, LangSwitch],
  template: `
    <section class="wrap">
      <div class="lang">
        <ft-lang-switch />
      </div>
      <h1>{{ i18n.t('loginTitle') }}</h1>
      <p>{{ i18n.t('loginLead') }}</p>
      <form (ngSubmit)="submit()">
        <label class="ft-field">
          <span>{{ i18n.t('email') }}</span>
          <input type="email" [(ngModel)]="email" name="email" required />
        </label>
        <label class="ft-field">
          <span>{{ i18n.t('password') }}</span>
          <input type="password" [(ngModel)]="password" name="password" required />
        </label>
        @if (error()) {
          <p class="ft-error">{{ error() }}</p>
        }
        <button class="ft-btn" type="submit" [disabled]="busy()">
          {{ i18n.t('loginSubmit') }}
        </button>
      </form>
    </section>
  `,
  styles: `
    .wrap {
      max-width: 24rem;
      margin: 4rem auto;
      padding: 0 1rem;
    }
    .lang {
      display: flex;
      justify-content: flex-end;
      margin-bottom: 0.75rem;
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
  readonly i18n = inject(LocaleStore);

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
              this.error.set(this.i18n.t('staffRequired'));
              return;
            }
            void this.router.navigateByUrl('/industries');
          },
        });
      },
      error: () => {
        this.busy.set(false);
        this.error.set(this.i18n.t('loginError'));
      },
    });
  }
}

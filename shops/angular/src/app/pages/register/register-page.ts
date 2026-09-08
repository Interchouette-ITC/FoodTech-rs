import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-register-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="row justify-content-center">
      <div class="col-md-6">
        <h1 class="h3">{{ i18n.t('registerTitle') }}</h1>
        <form (ngSubmit)="submit()">
          <div class="mb-3">
            <label class="form-label" for="reg-email">{{ i18n.t('contactEmail') }}</label>
            <input
              id="reg-email"
              class="form-control"
              type="email"
              [(ngModel)]="email"
              name="email"
              required
            />
          </div>
          <div class="mb-3">
            <label class="form-label" for="reg-password">{{ i18n.t('password') }}</label>
            <input
              id="reg-password"
              class="form-control"
              type="password"
              [(ngModel)]="password"
              name="password"
              required
              minlength="8"
            />
          </div>
          <div class="mb-3">
            <label class="form-label" for="reg-first">{{ i18n.t('firstName') }}</label>
            <input
              id="reg-first"
              class="form-control"
              [(ngModel)]="firstName"
              name="first"
              required
            />
          </div>
          <div class="mb-3">
            <label class="form-label" for="reg-last">{{ i18n.t('lastName') }}</label>
            <input id="reg-last" class="form-control" [(ngModel)]="lastName" name="last" required />
          </div>
          <div class="mb-3">
            <label class="form-label" for="reg-company">{{ i18n.t('company') }}</label>
            <input
              id="reg-company"
              class="form-control"
              [(ngModel)]="company"
              name="company"
              required
            />
          </div>
          @if (error()) {
            <p class="text-danger">{{ error() }}</p>
          }
          <button class="btn btn-primary" type="submit" [disabled]="busy()">
            {{ i18n.t('registerSubmit') }}
          </button>
        </form>
        <p class="mt-3">
          <a routerLink="/login">{{ i18n.t('alreadyRegistered') }}</a>
        </p>
      </div>
    </div>
  `,
})
export class RegisterPage {
  private readonly api = inject(FoodtechApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  email = '';
  password = '';
  firstName = '';
  lastName = '';
  company = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api
      .register({
        email: this.email,
        password: this.password,
        first_name: this.firstName,
        last_name: this.lastName,
        company: this.company,
      })
      .subscribe({
        next: (token) => {
          this.auth.setSession(token.token);
          this.busy.set(false);
          void this.router.navigateByUrl('/my-equipment');
        },
        error: () => {
          this.busy.set(false);
          this.error.set(this.i18n.t('registerError'));
        },
      });
  }
}

import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { AuthStore } from '../../core/auth.store';

@Component({
  selector: 'ft-register-page',
  imports: [FormsModule, RouterLink],
  template: `
    <h1>Register</h1>
    <form (ngSubmit)="submit()">
      <label class="ft-field"
        ><span>Email</span><input type="email" [(ngModel)]="email" name="email" required
      /></label>
      <label class="ft-field"
        ><span>Password</span
        ><input type="password" [(ngModel)]="password" name="password" required minlength="8"
      /></label>
      <label class="ft-field"
        ><span>First name</span><input [(ngModel)]="firstName" name="first" required
      /></label>
      <label class="ft-field"
        ><span>Last name</span><input [(ngModel)]="lastName" name="last" required
      /></label>
      <label class="ft-field"
        ><span>Company</span><input [(ngModel)]="company" name="company" required
      /></label>
      @if (error()) {
        <p class="ft-error">{{ error() }}</p>
      }
      <button class="ft-btn" type="submit" [disabled]="busy()">Create account</button>
    </form>
    <p><a routerLink="/login">Already registered?</a></p>
  `,
  styles: `
    h1 {
      font-family: var(--ft-display);
      font-weight: 400;
    }
    form {
      max-width: 28rem;
    }
  `,
})
export class RegisterPage {
  private readonly api = inject(FoodtechApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);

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
          this.error.set('Could not register. Check the form and try again.');
        },
      });
  }
}

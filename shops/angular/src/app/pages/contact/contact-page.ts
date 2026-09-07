import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ActivatedRoute } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';

@Component({
  selector: 'ft-contact-page',
  imports: [FormsModule],
  template: `
    <h1>Contact</h1>
    <p>Send a request about a listing or a general inquiry.</p>
    <form (ngSubmit)="submit()">
      <label class="ft-field"><span>Name</span><input [(ngModel)]="name" name="name" required /></label>
      <label class="ft-field"><span>Email</span><input type="email" [(ngModel)]="email" name="email" /></label>
      <label class="ft-field"><span>Phone</span><input [(ngModel)]="phone" name="phone" /></label>
      <label class="ft-field"><span>Company</span><input [(ngModel)]="company" name="company" /></label>
      <label class="ft-field"><span>Message</span><textarea rows="5" [(ngModel)]="message" name="message"></textarea></label>
      @if (error()) {
        <p class="ft-error">{{ error() }}</p>
      }
      @if (done()) {
        <p>Request sent (id {{ done() }}).</p>
      }
      <button class="ft-btn" type="submit" [disabled]="busy()">Send</button>
    </form>
  `,
  styles: `
    h1 {
      font-family: var(--ft-display);
      font-weight: 400;
    }
    form {
      max-width: 32rem;
    }
  `,
})
export class ContactPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly route = inject(ActivatedRoute);

  name = '';
  email = '';
  phone = '';
  company = '';
  message = '';
  equipmentId: number | null = null;

  readonly busy = signal(false);
  readonly error = signal<string | null>(null);
  readonly done = signal<number | null>(null);

  ngOnInit(): void {
    const raw = this.route.snapshot.queryParamMap.get('equipment_id');
    this.equipmentId = raw ? Number(raw) : null;
  }

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.done.set(null);
    this.api
      .createContact({
        equipment_id: this.equipmentId,
        name: this.name,
        email: this.email || undefined,
        phone: this.phone || undefined,
        company: this.company || undefined,
        message: this.message || undefined,
      })
      .subscribe({
        next: (value) => {
          this.busy.set(false);
          this.done.set(value.id);
        },
        error: () => {
          this.busy.set(false);
          this.error.set('Could not send the request.');
        },
      });
  }
}

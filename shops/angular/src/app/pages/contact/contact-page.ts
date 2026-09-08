import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ActivatedRoute } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-contact-page',
  imports: [FormsModule],
  template: `
    <h1 class="h3">{{ i18n.t('contactTitle') }}</h1>
    <p class="text-muted">{{ i18n.t('contactLead') }}</p>
    <form class="col-lg-7" (ngSubmit)="submit()">
      <div class="mb-3">
        <label class="form-label" for="contact-name">{{ i18n.t('contactName') }}</label>
        <input id="contact-name" class="form-control" [(ngModel)]="name" name="name" required />
      </div>
      <div class="mb-3">
        <label class="form-label" for="contact-email">{{ i18n.t('contactEmail') }}</label>
        <input
          id="contact-email"
          class="form-control"
          type="email"
          [(ngModel)]="email"
          name="email"
        />
      </div>
      <div class="mb-3">
        <label class="form-label" for="contact-phone">{{ i18n.t('contactPhone') }}</label>
        <input id="contact-phone" class="form-control" [(ngModel)]="phone" name="phone" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="contact-company">{{ i18n.t('contactCompany') }}</label>
        <input id="contact-company" class="form-control" [(ngModel)]="company" name="company" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="contact-message">{{ i18n.t('contactMessage') }}</label>
        <textarea
          id="contact-message"
          class="form-control"
          rows="5"
          [(ngModel)]="message"
          name="message"
        ></textarea>
      </div>
      @if (error()) {
        <p class="text-danger">{{ error() }}</p>
      }
      @if (done()) {
        <p class="text-success">{{ i18n.t('contactSent', { id: done() ?? 0 }) }}</p>
      }
      <button class="btn btn-primary" type="submit" [disabled]="busy()">
        {{ i18n.t('contactSend') }}
      </button>
    </form>
  `,
})
export class ContactPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly route = inject(ActivatedRoute);
  readonly i18n = inject(LocaleStore);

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
          this.error.set(this.i18n.t('contactError'));
        },
      });
  }
}

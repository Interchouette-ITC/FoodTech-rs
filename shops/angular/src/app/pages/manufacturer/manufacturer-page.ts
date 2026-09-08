import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-manufacturer-page',
  imports: [FormsModule, RouterLink],
  template: `
    <a routerLink="/my-equipment" class="text-muted small d-inline-block mb-3">{{
      i18n.t('equipmentBackList')
    }}</a>
    <h1 class="h3 mb-3">
      {{ exists() ? i18n.t('mfrEditTitle') : i18n.t('mfrCreateTitle') }}
    </h1>
    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }
    <form class="col-lg-8" (ngSubmit)="save()">
      <div class="mb-3">
        <label class="form-label" for="mfr-name">{{ i18n.t('mfrName') }}</label>
        <input id="mfr-name" class="form-control" [(ngModel)]="name" name="name" required />
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-country">{{ i18n.t('mfrCountry') }}</label>
        <input id="mfr-country" class="form-control" [(ngModel)]="country" name="country" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-website">{{ i18n.t('mfrWebsite') }}</label>
        <input id="mfr-website" class="form-control" [(ngModel)]="website" name="website" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-notes">{{ i18n.t('mfrNotes') }}</label>
        <textarea
          id="mfr-notes"
          class="form-control"
          rows="3"
          [(ngModel)]="notes"
          name="notes"
        ></textarea>
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-address">{{ i18n.t('mfrAddress') }}</label>
        <textarea
          id="mfr-address"
          class="form-control"
          rows="2"
          [(ngModel)]="address"
          name="address"
        ></textarea>
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-person">{{ i18n.t('mfrContactPerson') }}</label>
        <input id="mfr-person" class="form-control" [(ngModel)]="contactPerson" name="person" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-phone">{{ i18n.t('mfrContactPhone') }}</label>
        <input id="mfr-phone" class="form-control" [(ngModel)]="contactPhone" name="phone" />
      </div>
      <div class="mb-3">
        <label class="form-label" for="mfr-email">{{ i18n.t('mfrContactEmail') }}</label>
        <input id="mfr-email" class="form-control" [(ngModel)]="contactEmail" name="email" />
      </div>
      <button class="btn btn-primary" type="submit" [disabled]="busy()">
        {{ i18n.t('equipmentSave') }}
      </button>
    </form>
  `,
})
export class ManufacturerPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  readonly exists = signal(false);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  name = '';
  country = '';
  website = '';
  notes = '';
  address = '';
  contactPerson = '';
  contactPhone = '';
  contactEmail = '';

  ngOnInit(): void {
    this.api.getMyManufacturer().subscribe({
      next: (mfr) => {
        this.exists.set(true);
        this.name = mfr.name;
        this.country = mfr.country ?? '';
        this.website = mfr.website ?? '';
        this.notes = mfr.notes ?? '';
        this.address = mfr.address ?? '';
        this.contactPerson = mfr.contact_person ?? '';
        this.contactPhone = mfr.contact_phone ?? '';
        this.contactEmail = mfr.contact_email ?? '';
      },
      error: () => this.exists.set(false),
    });
  }

  save(): void {
    if (!this.name.trim()) {
      this.error.set(this.i18n.t('myEquipmentSaveFailed'));
      return;
    }
    const body = {
      name: this.name.trim(),
      country: this.country.trim() || undefined,
      website: this.website.trim() || undefined,
      notes: this.notes.trim() || undefined,
      address: this.address.trim() || undefined,
      contact_person: this.contactPerson.trim() || undefined,
      contact_phone: this.contactPhone.trim() || undefined,
      contact_email: this.contactEmail.trim() || undefined,
    };
    this.busy.set(true);
    this.error.set(null);
    const onDone = {
      next: () => {
        this.busy.set(false);
        this.auth.refreshMe().subscribe({
          next: () => void this.router.navigateByUrl('/my-equipment'),
          error: () => void this.router.navigateByUrl('/my-equipment'),
        });
      },
      error: () => {
        this.busy.set(false);
        this.error.set(this.i18n.t('myEquipmentSaveFailed'));
      },
    };
    if (this.exists()) {
      this.api.updateMyManufacturer(body).subscribe(onDone);
    } else {
      this.api.createMyManufacturer(body).subscribe(onDone);
    }
  }
}

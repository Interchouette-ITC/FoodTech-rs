import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { Manufacturer } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-manufacturers-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('manufacturersTitle') }}</h1>
    <div class="ft-panel">
      <h2>{{ editingId() === null ? i18n.t('create') : i18n.t('edit') }}</h2>
      <form (ngSubmit)="save()">
        <label class="ft-field"
          ><span>{{ i18n.t('name') }}</span
          ><input [(ngModel)]="name" name="name" required
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('country') }}</span
          ><input [(ngModel)]="country" name="country"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('website') }}</span
          ><input [(ngModel)]="website" name="website"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('contactEmail') }}</span
          ><input [(ngModel)]="contactEmail" name="email"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('contactPhone') }}</span
          ><input [(ngModel)]="contactPhone" name="phone"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('contactPerson') }}</span
          ><input [(ngModel)]="contactPerson" name="person"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('address') }}</span
          ><textarea rows="2" [(ngModel)]="address" name="address"></textarea>
        </label>
        <label class="ft-field"
          ><span>{{ i18n.t('notes') }}</span
          ><textarea rows="2" [(ngModel)]="notes" name="notes"></textarea>
        </label>
        @if (error()) {
          <p class="ft-error">{{ error() }}</p>
        }
        <div class="ft-actions">
          <button class="ft-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingId() !== null) {
            <button class="ft-btn secondary" type="button" (click)="resetForm()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
    </div>
    <table class="ft-table">
      <thead>
        <tr>
          <th>{{ i18n.t('name') }}</th>
          <th>{{ i18n.t('colCountry') }}</th>
          <th>{{ i18n.t('colWebsite') }}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (item of items(); track item.id) {
          <tr>
            <td>{{ item.name }}</td>
            <td>{{ item.country || '-' }}</td>
            <td>{{ item.website || '-' }}</td>
            <td class="ft-actions">
              <button class="ft-btn secondary" type="button" (click)="edit(item)">
                {{ i18n.t('edit') }}
              </button>
              <button class="ft-btn danger" type="button" (click)="remove(item.id)">
                {{ i18n.t('delete') }}
              </button>
            </td>
          </tr>
        }
      </tbody>
    </table>
  `,
  styles: `
    h1,
    h2 {
      font-family: var(--ft-display);
    }
  `,
})
export class ManufacturersPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<Manufacturer[]>([]);
  readonly editingId = signal<number | null>(null);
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
    this.reload();
  }

  reload(): void {
    this.api.listManufacturers().subscribe({
      next: (rows) => this.items.set(rows),
      error: () => this.error.set(this.i18n.t('loadManufacturersFailed')),
    });
  }

  resetForm(): void {
    this.editingId.set(null);
    this.name = '';
    this.country = '';
    this.website = '';
    this.notes = '';
    this.address = '';
    this.contactPerson = '';
    this.contactPhone = '';
    this.contactEmail = '';
    this.error.set(null);
  }

  edit(item: Manufacturer): void {
    this.editingId.set(item.id);
    this.name = item.name;
    this.country = item.country ?? '';
    this.website = item.website ?? '';
    this.notes = item.notes ?? '';
    this.address = item.address ?? '';
    this.contactPerson = item.contact_person ?? '';
    this.contactPhone = item.contact_phone ?? '';
    this.contactEmail = item.contact_email ?? '';
  }

  save(): void {
    this.error.set(null);
    const body = {
      name: this.name,
      country: this.country || undefined,
      website: this.website || undefined,
      notes: this.notes || undefined,
      address: this.address || undefined,
      contact_person: this.contactPerson || undefined,
      contact_phone: this.contactPhone || undefined,
      contact_email: this.contactEmail || undefined,
    };
    const id = this.editingId();
    const onDone = {
      next: () => {
        this.resetForm();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createManufacturer(body).subscribe(onDone);
    } else {
      this.api.updateManufacturer(id, body).subscribe(onDone);
    }
  }

  remove(id: number): void {
    this.api.deleteManufacturer(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }
}

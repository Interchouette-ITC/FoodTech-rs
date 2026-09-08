import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { Industry } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-industries-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('industriesTitle') }}</h1>
    <div class="ft-panel">
      <h2>{{ editingId() === null ? i18n.t('create') : i18n.t('edit') }}</h2>
      <form (ngSubmit)="save()">
        <label class="ft-field"
          ><span>{{ i18n.t('name') }}</span
          ><input [(ngModel)]="name" name="name" required
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('slugOptional') }}</span
          ><input [(ngModel)]="slug" name="slug"
        /></label>
        <label class="ft-field"
          ><span>{{ i18n.t('sortOrder') }}</span
          ><input type="number" [(ngModel)]="sortOrder" name="sort"
        /></label>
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
          <th>{{ i18n.t('colSlug') }}</th>
          <th>{{ i18n.t('colSort') }}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (item of items(); track item.id) {
          <tr>
            <td>{{ item.name }}</td>
            <td>{{ item.slug }}</td>
            <td>{{ item.sort_order }}</td>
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
export class IndustriesPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<Industry[]>([]);
  readonly editingId = signal<number | null>(null);
  readonly error = signal<string | null>(null);

  name = '';
  slug = '';
  sortOrder = 0;

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listIndustries().subscribe({
      next: (rows) => this.items.set(rows),
      error: () => this.error.set(this.i18n.t('loadIndustriesFailed')),
    });
  }

  resetForm(): void {
    this.editingId.set(null);
    this.name = '';
    this.slug = '';
    this.sortOrder = 0;
    this.error.set(null);
  }

  edit(item: Industry): void {
    this.editingId.set(item.id);
    this.name = item.name;
    this.slug = item.slug;
    this.sortOrder = item.sort_order;
  }

  save(): void {
    this.error.set(null);
    const body = {
      name: this.name,
      slug: this.slug || undefined,
      sort_order: this.sortOrder,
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
      this.api.createIndustry(body).subscribe(onDone);
    } else {
      this.api.updateIndustry(id, body).subscribe(onDone);
    }
  }

  remove(id: number): void {
    this.api.deleteIndustry(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }
}

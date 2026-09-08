import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { EquipmentCategory } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-categories-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('categoriesTitle') }}</h1>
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
        <label class="ft-field">
          <span>{{ i18n.t('parent') }}</span>
          <select [(ngModel)]="parentId" name="parent">
            <option [ngValue]="null">{{ i18n.t('none') }}</option>
            @for (item of items(); track item.id) {
              @if (item.id !== editingId()) {
                <option [ngValue]="item.id">{{ item.name }}</option>
              }
            }
          </select>
        </label>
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
          <th>{{ i18n.t('colParent') }}</th>
          <th>{{ i18n.t('colSort') }}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (item of items(); track item.id) {
          <tr>
            <td>{{ item.name }}</td>
            <td>{{ item.slug }}</td>
            <td>{{ parentName(item.parent_id) }}</td>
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
export class CategoriesPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<EquipmentCategory[]>([]);
  readonly editingId = signal<number | null>(null);
  readonly error = signal<string | null>(null);

  name = '';
  slug = '';
  parentId: number | null = null;
  sortOrder = 0;

  ngOnInit(): void {
    this.reload();
  }

  parentName(id: number | null): string {
    if (id === null) {
      return '-';
    }
    return this.items().find((row) => row.id === id)?.name ?? String(id);
  }

  reload(): void {
    this.api.listCategories().subscribe({
      next: (rows) => this.items.set(rows),
      error: () => this.error.set(this.i18n.t('loadCategoriesFailed')),
    });
  }

  resetForm(): void {
    this.editingId.set(null);
    this.name = '';
    this.slug = '';
    this.parentId = null;
    this.sortOrder = 0;
    this.error.set(null);
  }

  edit(item: EquipmentCategory): void {
    this.editingId.set(item.id);
    this.name = item.name;
    this.slug = item.slug;
    this.parentId = item.parent_id;
    this.sortOrder = item.sort_order;
  }

  save(): void {
    this.error.set(null);
    const body = {
      name: this.name,
      slug: this.slug || undefined,
      parent_id: this.parentId,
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
      this.api.createCategory(body).subscribe(onDone);
    } else {
      this.api.updateCategory(id, body).subscribe(onDone);
    }
  }

  remove(id: number): void {
    this.api.deleteCategory(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }
}

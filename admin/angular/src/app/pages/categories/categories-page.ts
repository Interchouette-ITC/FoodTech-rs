import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { EquipmentCategory } from '../../api/models';

@Component({
  selector: 'ft-categories-page',
  imports: [FormsModule],
  template: `
    <h1>Equipment categories</h1>
    <div class="ft-panel">
      <h2>{{ editingId() === null ? 'Create' : 'Edit' }}</h2>
      <form (ngSubmit)="save()">
        <label class="ft-field"
          ><span>Name</span><input [(ngModel)]="name" name="name" required
        /></label>
        <label class="ft-field"
          ><span>Slug (optional)</span><input [(ngModel)]="slug" name="slug"
        /></label>
        <label class="ft-field">
          <span>Parent</span>
          <select [(ngModel)]="parentId" name="parent">
            <option [ngValue]="null">None</option>
            @for (item of items(); track item.id) {
              @if (item.id !== editingId()) {
                <option [ngValue]="item.id">{{ item.name }}</option>
              }
            }
          </select>
        </label>
        <label class="ft-field"
          ><span>Sort order</span><input type="number" [(ngModel)]="sortOrder" name="sort"
        /></label>
        @if (error()) {
          <p class="ft-error">{{ error() }}</p>
        }
        <div class="ft-actions">
          <button class="ft-btn" type="submit">Save</button>
          @if (editingId() !== null) {
            <button class="ft-btn secondary" type="button" (click)="resetForm()">Cancel</button>
          }
        </div>
      </form>
    </div>
    <table class="ft-table">
      <thead>
        <tr>
          <th>Name</th>
          <th>Slug</th>
          <th>Parent</th>
          <th>Sort</th>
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
              <button class="ft-btn secondary" type="button" (click)="edit(item)">Edit</button>
              <button class="ft-btn danger" type="button" (click)="remove(item.id)">Delete</button>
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
      error: () => this.error.set('Could not load categories.'),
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
      error: () => this.error.set('Save failed.'),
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
      error: () => this.error.set('Delete failed (in use?).'),
    });
  }
}

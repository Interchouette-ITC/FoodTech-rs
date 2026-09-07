import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { Industry } from '../../api/models';

@Component({
  selector: 'ft-industries-page',
  imports: [FormsModule],
  template: `
    <h1>Industries</h1>
    <div class="ft-panel">
      <h2>{{ editingId() == null ? 'Create' : 'Edit' }}</h2>
      <form (ngSubmit)="save()">
        <label class="ft-field"><span>Name</span><input [(ngModel)]="name" name="name" required /></label>
        <label class="ft-field"><span>Slug (optional)</span><input [(ngModel)]="slug" name="slug" /></label>
        <label class="ft-field"
          ><span>Sort order</span><input type="number" [(ngModel)]="sortOrder" name="sort"
        /></label>
        @if (error()) {
          <p class="ft-error">{{ error() }}</p>
        }
        <div class="ft-actions">
          <button class="ft-btn" type="submit">Save</button>
          @if (editingId() != null) {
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
          <th>Sort</th>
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
export class IndustriesPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);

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
      error: () => this.error.set('Could not load industries.'),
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
      error: () => this.error.set('Save failed.'),
    };
    if (id == null) {
      this.api.createIndustry(body).subscribe(onDone);
    } else {
      this.api.updateIndustry(id, body).subscribe(onDone);
    }
  }

  remove(id: number): void {
    this.api.deleteIndustry(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set('Delete failed (in use?).'),
    });
  }
}

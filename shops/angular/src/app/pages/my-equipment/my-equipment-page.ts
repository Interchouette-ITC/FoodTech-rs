import { Component, OnInit, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentListItem } from '../../api/models';

@Component({
  selector: 'ft-my-equipment-page',
  imports: [RouterLink],
  template: `
    <h1>My equipment</h1>
    <p>Listings you own (published and drafts).</p>
    @if (error()) {
      <p class="ft-error">{{ error() }}</p>
    }
    <div class="ft-grid">
      @for (item of items(); track item.id) {
        <article class="card">
          <h2>{{ item.name }}</h2>
          <p>{{ item.short_description || item.category_name }}</p>
          <a [routerLink]="['/equipment', item.slug]">View public page</a>
        </article>
      } @empty {
        <p>No owned listings yet. Create them via the API for now.</p>
      }
    </div>
  `,
  styles: `
    h1 {
      font-family: var(--ft-display);
      font-weight: 400;
    }
    .card {
      background: var(--ft-card);
      border: 1px solid var(--ft-line);
      border-radius: 1rem;
      padding: 1rem;
    }
  `,
})
export class MyEquipmentPage implements OnInit {
  private readonly api = inject(FoodtechApi);

  readonly items = signal<EquipmentListItem[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.api.listMyEquipment().subscribe({
      next: (page) => this.items.set(page.items),
      error: () => this.error.set('Could not load your equipment.'),
    });
  }
}

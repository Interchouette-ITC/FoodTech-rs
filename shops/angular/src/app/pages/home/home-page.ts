import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentListItem, Lookups } from '../../api/models';

@Component({
  selector: 'ft-home-page',
  imports: [FormsModule, RouterLink],
  template: `
    <section class="hero">
      <p class="eyebrow">Industrial food equipment</p>
      <h1>FoodTech</h1>
      <p class="lede">Browse published listings from manufacturers and plant operators.</p>
    </section>

    <form class="filters" (ngSubmit)="load()">
      <label class="ft-field">
        <span>Search</span>
        <input [(ngModel)]="q" name="q" placeholder="Mixer, filler…" />
      </label>
      <label class="ft-field">
        <span>Industry</span>
        <select [(ngModel)]="industryId" name="industry">
          <option [ngValue]="undefined">All</option>
          @for (item of lookups()?.industries ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.name }}</option>
          }
        </select>
      </label>
      <button class="ft-btn" type="submit">Filter</button>
    </form>

    @if (error()) {
      <p class="ft-error">{{ error() }}</p>
    }

    <div class="ft-grid">
      @for (item of items(); track item.id) {
        <a class="card" [routerLink]="['/equipment', item.slug]">
          <div class="thumb" [style.backgroundImage]="'url(' + item.image_url + ')'"></div>
          <div class="body">
            <h2>{{ item.name }}</h2>
            <p>{{ item.short_description || item.category_name }}</p>
            <span>{{ item.manufacturer_name || 'Independent listing' }}</span>
          </div>
        </a>
      } @empty {
        <p>No published equipment yet.</p>
      }
    </div>
  `,
  styles: `
    .hero {
      margin-bottom: 1.5rem;
    }
    .eyebrow {
      text-transform: uppercase;
      letter-spacing: 0.12em;
      font-size: 0.75rem;
      color: var(--ft-muted);
      margin: 0 0 0.4rem;
    }
    h1 {
      font-family: var(--ft-display);
      font-size: clamp(2.6rem, 6vw, 4.4rem);
      margin: 0;
      font-weight: 400;
    }
    .lede {
      max-width: 36rem;
      color: var(--ft-muted);
    }
    .filters {
      display: grid;
      grid-template-columns: 2fr 1fr auto;
      gap: 0.75rem;
      align-items: end;
      margin-bottom: 1.4rem;
    }
    @media (max-width: 720px) {
      .filters {
        grid-template-columns: 1fr;
      }
    }
    .card {
      display: grid;
      background: var(--ft-card);
      border: 1px solid var(--ft-line);
      border-radius: 1rem;
      overflow: hidden;
      box-shadow: var(--ft-shadow);
      transition: transform 160ms ease;
    }
    .card:hover {
      transform: translateY(-3px);
    }
    .thumb {
      aspect-ratio: 4 / 3;
      background: #dde5e1 center / cover no-repeat;
    }
    .body {
      padding: 1rem;
      display: grid;
      gap: 0.35rem;
    }
    .body h2 {
      margin: 0;
      font-size: 1.15rem;
    }
    .body p,
    .body span {
      margin: 0;
      color: var(--ft-muted);
      font-size: 0.92rem;
    }
  `,
})
export class HomePage implements OnInit {
  private readonly api = inject(FoodtechApi);

  readonly items = signal<EquipmentListItem[]>([]);
  readonly lookups = signal<Lookups | null>(null);
  readonly error = signal<string | null>(null);

  q = '';
  industryId: number | undefined;

  ngOnInit(): void {
    this.api.lookups().subscribe({
      next: (value) => this.lookups.set(value),
      error: () => this.lookups.set(null),
    });
    this.load();
  }

  load(): void {
    this.error.set(null);
    this.api
      .listEquipment({
        q: this.q || undefined,
        industry_id: this.industryId,
        sort_by: 'newest',
      })
      .subscribe({
        next: (page) => this.items.set(page.items),
        error: () => this.error.set('Could not load catalog.'),
      });
  }
}

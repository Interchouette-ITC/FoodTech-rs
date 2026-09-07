import { Component, OnInit, inject, signal } from '@angular/core';
import { ActivatedRoute, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentDetail } from '../../api/models';

@Component({
  selector: 'ft-equipment-detail-page',
  imports: [RouterLink],
  template: `
    <a routerLink="/" class="back">← Catalog</a>
    @if (error()) {
      <p class="ft-error">{{ error() }}</p>
    } @else if (detail(); as item) {
      <article class="detail">
        <div class="media" [style.backgroundImage]="'url(' + primaryImage(item) + ')'"></div>
        <div class="copy">
          <p class="meta">{{ item.industry_name }} · {{ item.category_name }}</p>
          <h1>{{ item.name }}</h1>
          <p class="lede">{{ item.short_description }}</p>
          <p>{{ item.description }}</p>
          @if (item.manufacturer_name) {
            <p>
              Manufacturer:
              @if (item.manufacturer_website) {
                <a [href]="item.manufacturer_website" target="_blank" rel="noreferrer">{{
                  item.manufacturer_name
                }}</a>
              } @else {
                {{ item.manufacturer_name }}
              }
            </p>
          }
          <a class="ft-btn" [routerLink]="['/contact']" [queryParams]="{ equipment_id: item.id }"
            >Request contact</a
          >
          @if (item.specs.length) {
            <h2>Specs</h2>
            <ul>
              @for (spec of item.specs; track spec.id) {
                <li>
                  <strong>{{ spec.spec_key }}</strong>: {{ spec.spec_value }}
                  @if (spec.unit) {
                    {{ spec.unit }}
                  }
                </li>
              }
            </ul>
          }
        </div>
      </article>
    }
  `,
  styles: `
    .back {
      display: inline-block;
      margin-bottom: 1rem;
      color: var(--ft-muted);
    }
    .detail {
      display: grid;
      grid-template-columns: 1.1fr 1fr;
      gap: 1.5rem;
    }
    @media (max-width: 860px) {
      .detail {
        grid-template-columns: 1fr;
      }
    }
    .media {
      min-height: 320px;
      border-radius: 1.2rem;
      background: #d7e0db center / cover no-repeat;
      border: 1px solid var(--ft-line);
    }
    h1 {
      font-family: var(--ft-display);
      font-size: clamp(2rem, 4vw, 3rem);
      margin: 0.2rem 0 0.6rem;
      font-weight: 400;
    }
    .meta,
    .lede {
      color: var(--ft-muted);
    }
    ul {
      padding-left: 1.1rem;
    }
  `,
})
export class EquipmentDetailPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly route = inject(ActivatedRoute);

  readonly detail = signal<EquipmentDetail | null>(null);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    const key = this.route.snapshot.paramMap.get('key') ?? '';
    this.api.getEquipment(key).subscribe({
      next: (value) => this.detail.set(value),
      error: () => this.error.set('Equipment not found.'),
    });
  }

  primaryImage(item: EquipmentDetail): string {
    const primary = item.images.find((image) => image.is_primary) ?? item.images[0];
    return primary?.url ?? '';
  }
}

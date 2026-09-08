import { Component, OnInit, inject, signal } from '@angular/core';
import { ActivatedRoute, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentDetail } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-equipment-detail-page',
  imports: [RouterLink],
  template: `
    <a routerLink="/" class="text-muted small d-inline-block mb-3">{{ i18n.t('backCatalog') }}</a>
    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    } @else if (detail(); as item) {
      <div class="row g-3">
        <div class="col-md-6">
          <div class="mb-2">
            <img
              [src]="selectedUrl() || fallbackImage(item)"
              [alt]="item.name"
              class="img-fluid rounded shadow-sm"
            />
          </div>
          @if (item.images.length > 1) {
            <div class="row g-2">
              @for (image of item.images; track image.id) {
                <div class="col-3">
                  <button
                    type="button"
                    class="btn btn-link p-0 border-0 w-100"
                    (click)="selectedUrl.set(image.url)"
                  >
                    <img
                      [src]="image.url"
                      [alt]="image.alt_text || item.name"
                      class="img-thumbnail"
                      [class.border-primary]="image.is_primary"
                      style="height: 70px; object-fit: cover; width: 100%"
                    />
                  </button>
                </div>
              }
            </div>
          }
        </div>
        <div class="col-md-6">
          <h1 class="h4 mb-1">{{ item.name }}</h1>
          @if (item.model) {
            <div class="text-muted mb-2">{{ item.model }}</div>
          }
          <div class="mb-2">
            <span class="badge bg-secondary me-1">{{ item.industry_name }}</span>
            <span class="badge bg-secondary me-1">{{ item.category_name }}</span>
            @if (item.manufacturer_name) {
              <span class="badge bg-info">{{ item.manufacturer_name }}</span>
            }
          </div>
          @if (item.short_description) {
            <div class="alert alert-info py-2 px-3 small mb-3">{{ item.short_description }}</div>
          }
          @if (item.description) {
            <div class="mb-3">
              <h6 class="fw-bold mb-1">{{ i18n.t('description') }}</h6>
              <div class="small">{{ item.description }}</div>
            </div>
          }
          @if (item.specs.length) {
            <div class="mb-3">
              <h6 class="fw-bold mb-1">{{ i18n.t('specs') }}</h6>
              <table class="table table-sm table-striped mb-2">
                <tbody>
                  @for (spec of item.specs; track spec.id) {
                    <tr>
                      <th class="small">{{ spec.spec_key }}</th>
                      <td class="small">{{ spec.spec_value }} {{ spec.unit || '' }}</td>
                    </tr>
                  }
                </tbody>
              </table>
            </div>
          }
          @if (item.manufacturer_name) {
            <p class="small">
              {{ i18n.t('manufacturer') }}:
              @if (item.manufacturer_website) {
                <a [href]="item.manufacturer_website" target="_blank" rel="noreferrer">{{
                  item.manufacturer_name
                }}</a>
              } @else {
                {{ item.manufacturer_name }}
              }
            </p>
          }
          <a
            class="btn btn-primary btn-sm"
            [routerLink]="['/contact']"
            [queryParams]="{ equipment_id: item.id }"
            >{{ i18n.t('request') }}</a
          >
        </div>
      </div>
    }
  `,
})
export class EquipmentDetailPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly route = inject(ActivatedRoute);
  readonly i18n = inject(LocaleStore);

  readonly detail = signal<EquipmentDetail | null>(null);
  readonly error = signal<string | null>(null);
  readonly selectedUrl = signal<string | null>(null);

  ngOnInit(): void {
    const key = this.route.snapshot.paramMap.get('key') ?? '';
    this.api.getEquipment(key).subscribe({
      next: (value) => this.detail.set(value),
      error: () => this.error.set(this.i18n.t('notFound')),
    });
  }

  fallbackImage(item: EquipmentDetail): string {
    const primary = item.images.find((image) => image.is_primary) ?? item.images[0];
    return primary?.url || '/images/no-image.png';
  }
}

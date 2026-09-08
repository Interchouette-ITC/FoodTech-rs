import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentListItem, Lookups } from '../../api/models';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-home-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="d-flex justify-content-between align-items-center mb-4 flex-wrap gap-2">
      <h1 class="h3 mb-0">{{ i18n.t('catalogTitle') }}</h1>
      <div class="text-muted">
        {{ i18n.t('catalogFound', { n: totalItems() }) }}
      </div>
    </div>

    <div class="row g-4">
      <div class="col-lg-3 col-md-4">
        <div class="p-3 bg-white border rounded-4 shadow-sm">
          <form class="equipment-filters sticky" (ngSubmit)="load(1)">
            <div class="mb-3">
              <label class="form-label" for="query">{{ i18n.t('filterSearch') }}</label>
              <input id="query" class="form-control" [(ngModel)]="q" name="q" />
            </div>
            <div class="mb-3">
              <label class="form-label" for="industry">{{ i18n.t('filterIndustry') }}</label>
              <select id="industry" class="form-select" [(ngModel)]="industryId" name="industry">
                <option [ngValue]="undefined">{{ i18n.t('filterAllIndustries') }}</option>
                @for (item of lookups()?.industries ?? []; track item.id) {
                  <option [ngValue]="item.id">{{ item.name }}</option>
                }
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="category">{{ i18n.t('filterCategory') }}</label>
              <select id="category" class="form-select" [(ngModel)]="categoryId" name="category">
                <option [ngValue]="undefined">{{ i18n.t('filterAllCategories') }}</option>
                @for (item of lookups()?.equipment_categories ?? []; track item.id) {
                  <option [ngValue]="item.id">{{ item.name }}</option>
                }
              </select>
            </div>
            @if (showManufacturerFilter()) {
              <div class="mb-3">
                <label class="form-label" for="mfg">{{ i18n.t('filterManufacturer') }}</label>
                <select id="mfg" class="form-select" [(ngModel)]="manufacturerId" name="mfg">
                  <option [ngValue]="undefined">{{ i18n.t('filterAllManufacturers') }}</option>
                  @for (item of lookups()?.manufacturers ?? []; track item.id) {
                    <option [ngValue]="item.id">{{ item.name }}</option>
                  }
                </select>
              </div>
            }
            <div class="d-grid gap-2">
              <button class="btn btn-primary" type="submit">{{ i18n.t('filterApply') }}</button>
              <button class="btn btn-outline-secondary" type="button" (click)="reset()">
                {{ i18n.t('filterReset') }}
              </button>
            </div>
          </form>
        </div>

        @if (hotOffers().length) {
          <div class="mt-4 bg-white border rounded-4 shadow-sm p-3">
            <h6 class="text-primary fw-semibold mb-3 d-flex align-items-center">
              <i class="bi bi-fire text-danger me-2"></i> {{ i18n.t('hotOffers') }}
            </h6>
            <div class="list-group list-group-flush small">
              @for (offer of hotOffers(); track offer.id) {
                <a
                  class="list-group-item list-group-item-action border-0 rounded px-2 py-2 mb-1 bg-light-subtle"
                  [routerLink]="['/equipment', offer.slug]"
                >
                  <div class="fw-semibold text-dark text-truncate">{{ offer.name }}</div>
                  @if (offer.short_description) {
                    <small class="text-muted text-truncate d-block">{{
                      truncate(offer.short_description, 60)
                    }}</small>
                  }
                </a>
              }
            </div>
          </div>
        }
      </div>

      <div class="col-lg-9 col-md-8">
        <div
          class="d-flex justify-content-between align-items-center mb-3 flex-wrap gap-3 py-2 px-3 bg-white border rounded-4 shadow-sm"
        >
          <div class="text-muted small fw-medium">
            {{ i18n.t('catalogPage', { current: page(), total: totalPages() }) }}
          </div>
          <div class="d-flex align-items-center gap-3 flex-wrap">
            <div class="d-flex align-items-center gap-2">
              <span class="text-muted small">{{ i18n.t('catalogPageSize') }}</span>
              <select
                class="form-select form-select-sm border-0 shadow-sm bg-light rounded-3"
                style="width: 80px"
                [(ngModel)]="pageSize"
                name="pageSize"
                (ngModelChange)="load(1)"
              >
                <option [ngValue]="12">12</option>
                <option [ngValue]="24">24</option>
                <option [ngValue]="48">48</option>
              </select>
            </div>
            <div class="btn-group" role="group">
              <button
                type="button"
                class="btn btn-sm"
                [class.btn-primary]="viewMode() === 'cards'"
                [class.btn-outline-primary]="viewMode() !== 'cards'"
                (click)="viewMode.set('cards')"
              >
                {{ i18n.t('catalogViewCards') }}
              </button>
              <button
                type="button"
                class="btn btn-sm"
                [class.btn-primary]="viewMode() === 'list'"
                [class.btn-outline-primary]="viewMode() !== 'list'"
                (click)="viewMode.set('list')"
              >
                {{ i18n.t('catalogViewList') }}
              </button>
            </div>
          </div>
        </div>

        @if (error()) {
          <p class="text-danger">{{ error() }}</p>
        }

        @if (viewMode() === 'cards') {
          <div class="row row-cols-1 row-cols-md-2 row-cols-lg-3 g-4">
            @for (item of items(); track item.id) {
              <div class="col">
                <div
                  class="card h-100 shadow-sm d-flex flex-column equipment-card border-0 rounded-4 overflow-hidden"
                >
                  <a [routerLink]="['/equipment', item.slug]" class="equipment-image-link">
                    <img
                      [src]="imageOf(item)"
                      class="card-img-top equipment-image"
                      [alt]="item.name"
                    />
                    <div class="image-overlay">
                      <span class="view-details-text">{{ i18n.t('viewDetails') }}</span>
                    </div>
                  </a>
                  <div class="card-body flex-grow-1 d-flex flex-column p-3">
                    <h5 class="card-title mb-1 text-truncate">
                      <a
                        [routerLink]="['/equipment', item.slug]"
                        class="text-decoration-none equipment-title-link"
                        >{{ item.name }}</a
                      >
                    </h5>
                    @if (item.model) {
                      <h6 class="card-subtitle mb-2 text-muted small">{{ item.model }}</h6>
                    }
                    <p class="card-text text-muted small flex-grow-1 mb-2">
                      {{ truncate(item.short_description, 80) }}
                    </p>
                  </div>
                  <div class="card-footer bg-white border-0 border-top pt-2 pb-3 px-3 mt-auto">
                    <div class="d-flex justify-content-between align-items-center flex-wrap gap-2">
                      <div class="small text-muted flex-grow-1 text-truncate">
                        {{ item.industry_name }} · {{ item.category_name }} ·
                        {{ item.manufacturer_name || i18n.t('independent') }}
                      </div>
                      <a
                        class="btn btn-primary btn-sm rounded-pill px-3"
                        [routerLink]="['/contact']"
                        [queryParams]="{ equipment_id: item.id }"
                        >{{ i18n.t('request') }}</a
                      >
                    </div>
                  </div>
                </div>
              </div>
            } @empty {
              <p>{{ i18n.t('emptyCatalog') }}</p>
            }
          </div>
        } @else {
          @for (item of items(); track item.id) {
            <div class="card mb-3 shadow-sm equipment-list-item border-0 rounded-4 overflow-hidden">
              <div class="row g-0 align-items-center">
                <div class="col-md-2">
                  <a [routerLink]="['/equipment', item.slug]" class="equipment-image-link">
                    <img
                      [src]="imageOf(item)"
                      class="img-fluid equipment-image rounded-start"
                      [alt]="item.name"
                      style="height: 120px; object-fit: cover; width: 100%"
                    />
                  </a>
                </div>
                <div class="col-md-7">
                  <div class="card-body py-3 px-3">
                    <h5 class="card-title mb-1">
                      <a
                        [routerLink]="['/equipment', item.slug]"
                        class="text-decoration-none equipment-title-link"
                        >{{ item.name }}</a
                      >
                    </h5>
                    <p class="card-text text-muted small mb-0">
                      {{ item.short_description || item.category_name }}
                    </p>
                  </div>
                </div>
                <div class="col-md-3 text-end pe-3">
                  <a
                    class="btn btn-primary btn-sm rounded-pill"
                    [routerLink]="['/contact']"
                    [queryParams]="{ equipment_id: item.id }"
                    >{{ i18n.t('request') }}</a
                  >
                </div>
              </div>
            </div>
          } @empty {
            <p>{{ i18n.t('emptyCatalog') }}</p>
          }
        }

        @if (totalPages() > 1) {
          <nav class="mt-4">
            <ul class="pagination justify-content-center">
              <li class="page-item" [class.disabled]="page() <= 1">
                <button class="page-link" type="button" (click)="load(page() - 1)">&laquo;</button>
              </li>
              <li class="page-item disabled">
                <span class="page-link">{{ page() }} / {{ totalPages() }}</span>
              </li>
              <li class="page-item" [class.disabled]="page() >= totalPages()">
                <button class="page-link" type="button" (click)="load(page() + 1)">&raquo;</button>
              </li>
            </ul>
          </nav>
        }
      </div>
    </div>
  `,
})
export class HomePage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly auth = inject(AuthStore);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<EquipmentListItem[]>([]);
  readonly hotOffers = signal<EquipmentListItem[]>([]);
  readonly lookups = signal<Lookups | null>(null);
  readonly error = signal<string | null>(null);
  readonly page = signal(1);
  readonly totalPages = signal(1);
  readonly totalItems = signal(0);
  readonly viewMode = signal<'cards' | 'list'>('cards');

  q = '';
  industryId: number | undefined;
  categoryId: number | undefined;
  manufacturerId: number | undefined;
  pageSize = 12;

  ngOnInit(): void {
    this.api.lookups().subscribe({
      next: (value) => this.lookups.set(value),
      error: () => this.lookups.set(null),
    });
    this.api.listEquipment({ sort_by: 'newest', page_size: 5 }).subscribe({
      next: (page) => this.hotOffers.set(page.items.slice(0, 5)),
    });
    this.load(1);
  }

  showManufacturerFilter(): boolean {
    const roles = this.auth.me()?.roles ?? [];
    return roles.some((role) => role === 'Admin' || role === 'Moderator' || role === 'Manager');
  }

  reset(): void {
    this.q = '';
    this.industryId = undefined;
    this.categoryId = undefined;
    this.manufacturerId = undefined;
    this.load(1);
  }

  load(page: number): void {
    if (page < 1) {
      return;
    }
    this.error.set(null);
    this.api
      .listEquipment({
        q: this.q || undefined,
        industry_id: this.industryId,
        equipment_category_id: this.categoryId,
        manufacturer_id: this.manufacturerId,
        page,
        page_size: this.pageSize,
        sort_by: 'newest',
      })
      .subscribe({
        next: (result) => {
          this.items.set(result.items);
          this.page.set(result.page);
          this.totalPages.set(result.total_pages);
          this.totalItems.set(result.total_items);
        },
        error: () => this.error.set(this.i18n.t('loadError')),
      });
  }

  imageOf(item: EquipmentListItem): string {
    return item.image_url || '/images/no-image.png';
  }

  truncate(value: string | null, max: number): string {
    if (!value) {
      return '';
    }
    return value.length > max ? `${value.slice(0, max)}...` : value;
  }
}

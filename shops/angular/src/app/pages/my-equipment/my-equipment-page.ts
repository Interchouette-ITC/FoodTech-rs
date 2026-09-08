import { Component, OnInit, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentListItem } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-my-equipment-page',
  imports: [RouterLink],
  template: `
    <div class="d-flex justify-content-between align-items-center mb-3 flex-wrap gap-2">
      <div>
        <h1 class="h3 mb-1">{{ i18n.t('myEquipmentTitle') }}</h1>
        <p class="text-muted mb-0">{{ i18n.t('myEquipmentLead') }}</p>
      </div>
      <a routerLink="/my-equipment/new" class="btn btn-primary">
        <i class="bi bi-plus-circle me-1"></i>{{ i18n.t('myEquipmentAdd') }}
      </a>
    </div>

    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }

    @if (items().length === 0 && !error()) {
      <div class="text-center text-muted py-5">
        <i class="bi bi-inbox display-4"></i>
        <p class="mt-3 fs-5">{{ i18n.t('myEquipmentEmpty') }}</p>
        <a routerLink="/my-equipment/new" class="btn btn-outline-primary mt-2">
          <i class="bi bi-plus-circle me-1"></i>{{ i18n.t('myEquipmentCreateFirst') }}
        </a>
      </div>
    } @else {
      <div class="row row-cols-1 row-cols-sm-2 row-cols-md-3 row-cols-lg-4 g-4">
        @for (item of items(); track item.id) {
          <div class="col">
            <div class="card h-100 border-0 shadow-sm rounded-4 overflow-hidden">
              <div class="ratio ratio-4x3 bg-light">
                <img
                  [src]="item.image_url || '/images/no-image.png'"
                  class="card-img-top object-fit-cover"
                  [alt]="item.name"
                />
              </div>
              <div class="card-body d-flex flex-column">
                <h2 class="h5 card-title text-truncate">{{ item.name }}</h2>
                <p class="card-text small text-muted mb-2">
                  <i class="bi bi-tags me-1"></i>{{ item.category_name }}<br />
                  <i class="bi bi-diagram-3 me-1"></i>{{ item.industry_name }}
                </p>
                <p class="flex-grow-1 small">{{ item.short_description }}</p>
                <div class="d-flex justify-content-between mt-2 gap-1 flex-wrap">
                  <a
                    class="btn btn-sm btn-outline-primary"
                    [routerLink]="['/my-equipment', item.id, 'edit']"
                  >
                    <i class="bi bi-pencil"></i> {{ i18n.t('myEquipmentEdit') }}
                  </a>
                  <button
                    type="button"
                    class="btn btn-sm btn-outline-secondary"
                    (click)="duplicate(item)"
                    [attr.aria-label]="i18n.t('myEquipmentDuplicateConfirm', { name: item.name })"
                  >
                    <i class="bi bi-files"></i>
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm btn-outline-danger"
                    (click)="remove(item)"
                    [attr.aria-label]="i18n.t('myEquipmentDeleteConfirm', { name: item.name })"
                  >
                    <i class="bi bi-trash"></i>
                  </button>
                </div>
                <a class="small mt-2" [routerLink]="['/equipment', item.slug]">{{
                  i18n.t('viewPublic')
                }}</a>
              </div>
            </div>
          </div>
        }
      </div>
    }
  `,
})
export class MyEquipmentPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<EquipmentListItem[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listMyEquipment().subscribe({
      next: (page) => this.items.set(page.items),
      error: () => this.error.set(this.i18n.t('loadError')),
    });
  }

  duplicate(item: EquipmentListItem): void {
    if (!globalThis.confirm(this.i18n.t('myEquipmentDuplicateConfirm', { name: item.name }))) {
      return;
    }
    this.api.duplicateMyEquipment(item.id).subscribe({
      next: (created) => void this.router.navigate(['/my-equipment', created.id, 'edit']),
      error: () => this.error.set(this.i18n.t('myEquipmentDupFailed')),
    });
  }

  remove(item: EquipmentListItem): void {
    if (!globalThis.confirm(this.i18n.t('myEquipmentDeleteConfirm', { name: item.name }))) {
      return;
    }
    this.api.deleteMyEquipment(item.id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('myEquipmentDeleteFailed')),
    });
  }
}

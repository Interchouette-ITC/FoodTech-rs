import { Component, OnInit, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentListItem } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-my-equipment-page',
  imports: [RouterLink],
  template: `
    <h1 class="h3">{{ i18n.t('myEquipmentTitle') }}</h1>
    <p class="text-muted">{{ i18n.t('myEquipmentLead') }}</p>
    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }
    <div class="row g-3">
      @for (item of items(); track item.id) {
        <div class="col-md-6">
          <div class="card shadow-sm border-0 rounded-4">
            <div class="card-body">
              <h2 class="h5">{{ item.name }}</h2>
              <p class="text-muted small">{{ item.short_description || item.category_name }}</p>
              <a [routerLink]="['/equipment', item.slug]">{{ i18n.t('viewPublic') }}</a>
            </div>
          </div>
        </div>
      } @empty {
        <p>{{ i18n.t('myEquipmentEmpty') }}</p>
      }
    </div>
  `,
})
export class MyEquipmentPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<EquipmentListItem[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.api.listMyEquipment().subscribe({
      next: (page) => this.items.set(page.items),
      error: () => this.error.set(this.i18n.t('loadError')),
    });
  }
}

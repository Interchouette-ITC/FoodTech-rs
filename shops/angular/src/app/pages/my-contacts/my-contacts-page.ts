import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { MyContactRequest } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

const STATUSES = ['New', 'InProgress', 'Done', 'Closed', 'Spam'];

@Component({
  selector: 'ft-my-contacts-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="d-flex justify-content-between align-items-center mb-3 flex-wrap gap-2">
      <h1 class="h3 mb-0">{{ i18n.t('myContactsTitle') }}</h1>
      <a routerLink="/my-equipment" class="btn btn-outline-secondary btn-sm">{{
        i18n.t('equipmentBackList')
      }}</a>
    </div>
    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }
    @if (items().length === 0 && !error()) {
      <div class="alert alert-info">{{ i18n.t('myContactsEmpty') }}</div>
    } @else {
      <div class="table-responsive">
        <table class="table table-hover align-middle">
          <thead>
            <tr>
              <th>{{ i18n.t('myContactsWhen') }}</th>
              <th>{{ i18n.t('myContactsEquipment') }}</th>
              <th>{{ i18n.t('myContactsContact') }}</th>
              <th>{{ i18n.t('myContactsMessage') }}</th>
              <th>{{ i18n.t('myContactsStatus') }}</th>
            </tr>
          </thead>
          <tbody>
            @for (item of items(); track item.id) {
              <tr>
                <td class="text-nowrap small">{{ item.created_at }}</td>
                <td>
                  <strong>{{ item.equipment_name || '-' }}</strong>
                  <div class="small">
                    @if (item.is_my_equipment) {
                      <span class="badge bg-success me-1">{{ i18n.t('myContactsMineEq') }}</span>
                    }
                    @if (item.is_my_manufacturer) {
                      <span class="badge bg-info">{{ i18n.t('myContactsMineMfr') }}</span>
                    }
                  </div>
                </td>
                <td>
                  <div>{{ item.name }}</div>
                  <div class="small text-muted">
                    {{ item.email || item.phone || item.company || '-' }}
                  </div>
                </td>
                <td class="small text-truncate" style="max-width: 14rem">
                  {{ item.message || '-' }}
                </td>
                <td>
                  <select
                    class="form-select form-select-sm"
                    [ngModel]="item.status"
                    (ngModelChange)="setStatus(item, $event)"
                    [name]="'st-' + item.id"
                  >
                    @for (status of statuses; track status) {
                      <option [ngValue]="status">{{ status }}</option>
                    }
                  </select>
                </td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    }
  `,
})
export class MyContactsPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  readonly i18n = inject(LocaleStore);

  readonly statuses = STATUSES;
  readonly items = signal<MyContactRequest[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listMyContacts().subscribe({
      next: (page) => this.items.set(page.items),
      error: () => this.error.set(this.i18n.t('loadError')),
    });
  }

  setStatus(item: MyContactRequest, status: string): void {
    this.api.patchMyContactStatus(item.id, status).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('myContactsStatusFailed')),
    });
  }
}

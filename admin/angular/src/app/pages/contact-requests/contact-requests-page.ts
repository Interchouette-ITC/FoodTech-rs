import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { AdminContactRequest } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

const STATUSES = ['New', 'InProgress', 'Done', 'Closed', 'Spam'];

@Component({
  selector: 'ft-contact-requests-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('contactsTitle') }}</h1>
    @if (error()) {
      <p class="ft-error">{{ error() }}</p>
    }
    <table class="ft-table">
      <thead>
        <tr>
          <th>{{ i18n.t('colWhen') }}</th>
          <th>{{ i18n.t('colName') }}</th>
          <th>{{ i18n.t('colEquipment') }}</th>
          <th>{{ i18n.t('colMessage') }}</th>
          <th>{{ i18n.t('colStatus') }}</th>
        </tr>
      </thead>
      <tbody>
        @for (item of items(); track item.id) {
          <tr>
            <td>{{ item.created_at }}</td>
            <td>
              <div>{{ item.name }}</div>
              <div class="muted">{{ item.email || item.phone || '-' }}</div>
            </td>
            <td>{{ item.equipment_name || '-' }}</td>
            <td>{{ item.message || '-' }}</td>
            <td>
              <select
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
  `,
  styles: `
    h1 {
      font-family: var(--ft-display);
    }
    .muted {
      color: var(--ft-muted);
      font-size: 0.85rem;
    }
  `,
})
export class ContactRequestsPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly statuses = STATUSES;
  readonly items = signal<AdminContactRequest[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listContacts().subscribe({
      next: (page) => this.items.set(page.items),
      error: () => this.error.set(this.i18n.t('loadContactsFailed')),
    });
  }

  setStatus(item: AdminContactRequest, status: string): void {
    this.api.patchContactStatus(item.id, status).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('updateStatusFailed')),
    });
  }
}

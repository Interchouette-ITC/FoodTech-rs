import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { FoodtechAdminApi } from '../../api/foodtech-admin.api';
import { AdminUser, Manufacturer } from '../../api/models';

const ROLE_OPTIONS = ['Admin', 'Moderator', 'Manager', 'User'];

@Component({
  selector: 'ft-users-page',
  imports: [FormsModule],
  template: `
    <h1>Users</h1>
    @if (error()) {
      <p class="ft-error">{{ error() }}</p>
    }
    <table class="ft-table">
      <thead>
        <tr>
          <th>Email</th>
          <th>Name</th>
          <th>Roles</th>
          <th>Manufacturer</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (user of items(); track user.id) {
          <tr>
            <td>{{ user.email }}</td>
            <td>{{ user.first_name }} {{ user.last_name }}</td>
            <td>
              <div class="roles">
                @for (role of roleOptions; track role) {
                  <label>
                    <input
                      type="checkbox"
                      [checked]="user.roles.includes(role)"
                      (change)="toggleRole(user, role, $event)"
                    />
                    {{ role }}
                  </label>
                }
              </div>
            </td>
            <td>
              <select
                [ngModel]="user.manufacturer_id"
                (ngModelChange)="setManufacturer(user, $event)"
                [name]="'mfg-' + user.id"
              >
                <option [ngValue]="null">None</option>
                @for (m of manufacturers(); track m.id) {
                  <option [ngValue]="m.id">{{ m.name }}</option>
                }
              </select>
            </td>
            <td>
              <button class="ft-btn secondary" type="button" (click)="saveRoles(user)">
                Save roles
              </button>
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
    .roles {
      display: grid;
      gap: 0.25rem;
    }
    select {
      min-width: 10rem;
    }
  `,
})
export class UsersPage implements OnInit {
  private readonly api = inject(FoodtechAdminApi);

  readonly roleOptions = ROLE_OPTIONS;
  readonly items = signal<AdminUser[]>([]);
  readonly manufacturers = signal<Manufacturer[]>([]);
  readonly error = signal<string | null>(null);

  private readonly draftRoles = new Map<string, string[]>();

  ngOnInit(): void {
    this.api.listManufacturers().subscribe({
      next: (rows) => this.manufacturers.set(rows),
    });
    this.reload();
  }

  reload(): void {
    this.api.listUsers().subscribe({
      next: (page) => {
        this.items.set(page.items);
        this.draftRoles.clear();
        for (const user of page.items) {
          this.draftRoles.set(user.id, [...user.roles]);
        }
      },
      error: () => this.error.set('Could not load users.'),
    });
  }

  toggleRole(user: AdminUser, role: string, event: Event): void {
    const checked = (event.target as HTMLInputElement).checked;
    const current = this.draftRoles.get(user.id) ?? [...user.roles];
    const next = checked
      ? Array.from(new Set([...current, role]))
      : current.filter((item) => item !== role);
    this.draftRoles.set(user.id, next);
  }

  saveRoles(user: AdminUser): void {
    const roles = this.draftRoles.get(user.id) ?? user.roles;
    this.api.setUserRoles(user.id, roles).subscribe({
      next: () => this.reload(),
      error: () => this.error.set('Could not save roles.'),
    });
  }

  setManufacturer(user: AdminUser, manufacturerId: number | null): void {
    this.api.setUserManufacturer(user.id, manufacturerId).subscribe({
      next: () => this.reload(),
      error: () => this.error.set('Could not assign manufacturer.'),
    });
  }
}

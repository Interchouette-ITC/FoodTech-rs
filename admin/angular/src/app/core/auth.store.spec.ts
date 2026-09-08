import { TestBed } from '@angular/core/testing';
import { of, throwError } from 'rxjs';

import { FoodtechAdminApi } from '../api/foodtech-admin.api';
import { AuthStore } from './auth.store';

describe('AuthStore', () => {
  let store: AuthStore;
  const api = {
    me: vi.fn(),
    logout: vi.fn(() => of(undefined)),
  };

  beforeEach(() => {
    localStorage.clear();
    api.me.mockReset();
    api.logout.mockReset();
    api.logout.mockReturnValue(of(undefined));
    TestBed.configureTestingModule({
      providers: [AuthStore, { provide: FoodtechAdminApi, useValue: api }],
    });
    store = TestBed.inject(AuthStore);
  });

  it('reports staff when Admin role is present', () => {
    store.setSession('tok');
    api.me.mockReturnValue(
      of({
        id: 'u1',
        email: 'admin@foodtech.com',
        first_name: 'A',
        last_name: 'B',
        company: 'Co',
        roles: ['Admin'],
      }),
    );
    let ok = false;
    store.ensureStaff().subscribe((value) => {
      ok = value;
    });
    expect(ok).toBe(true);
    expect(store.isStaff()).toBe(true);
  });

  it('rejects non-staff roles', () => {
    store.setSession('tok');
    api.me.mockReturnValue(
      of({
        id: 'u2',
        email: 'user@example.com',
        first_name: 'U',
        last_name: 'Ser',
        company: 'Co',
        roles: ['User'],
      }),
    );
    let ok = true;
    store.ensureStaff().subscribe((value) => {
      ok = value;
    });
    expect(ok).toBe(false);
  });

  it('clears session when me fails', () => {
    store.setSession('tok');
    api.me.mockReturnValue(throwError(() => new Error('401')));
    let ok = true;
    store.ensureStaff().subscribe((value) => {
      ok = value;
    });
    expect(ok).toBe(false);
    expect(store.token()).toBeNull();
  });
});

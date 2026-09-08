import { Injectable, inject } from '@angular/core';
import { Observable } from 'rxjs';

import { ApiClient } from './api-client';
import {
  AdminContactRequest,
  AdminUser,
  EquipmentCategory,
  Industry,
  Manufacturer,
  MeResponse,
  PageResponse,
  TokenResponse,
} from './models';

@Injectable({ providedIn: 'root' })
export class FoodtechAdminApi {
  private readonly api = inject(ApiClient);

  login(body: { email: string; password: string }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/login'), body);
  }

  logout(): Observable<void> {
    return this.api.http.post<void>(this.api.url('/v1/auth/logout'), {});
  }

  me(): Observable<MeResponse> {
    return this.api.http.get<MeResponse>(this.api.url('/v1/auth/me'));
  }

  listIndustries(): Observable<Industry[]> {
    return this.api.http.get<Industry[]>(this.api.url('/v1/admin/industries'));
  }

  createIndustry(body: {
    name: string;
    slug?: string;
    sort_order?: number;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/industries'), body);
  }

  updateIndustry(
    id: number,
    body: { name: string; slug?: string; sort_order?: number },
  ): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/industries/${id}`), body);
  }

  deleteIndustry(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/industries/${id}`));
  }

  listCategories(): Observable<EquipmentCategory[]> {
    return this.api.http.get<EquipmentCategory[]>(this.api.url('/v1/admin/equipment-categories'));
  }

  createCategory(body: {
    name: string;
    slug?: string;
    parent_id?: number | null;
    sort_order?: number;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(
      this.api.url('/v1/admin/equipment-categories'),
      body,
    );
  }

  updateCategory(
    id: number,
    body: {
      name: string;
      slug?: string;
      parent_id?: number | null;
      sort_order?: number;
    },
  ): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/equipment-categories/${id}`), body);
  }

  deleteCategory(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/equipment-categories/${id}`));
  }

  listManufacturers(): Observable<Manufacturer[]> {
    return this.api.http.get<Manufacturer[]>(this.api.url('/v1/admin/manufacturers'));
  }

  createManufacturer(body: Partial<Manufacturer> & { name: string }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/manufacturers'), body);
  }

  updateManufacturer(id: number, body: Partial<Manufacturer> & { name: string }): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/manufacturers/${id}`), body);
  }

  deleteManufacturer(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/manufacturers/${id}`));
  }

  listUsers(page = 1): Observable<PageResponse<AdminUser>> {
    return this.api.http.get<PageResponse<AdminUser>>(
      this.api.url(`/v1/admin/users?page=${page}`),
    );
  }

  setUserRoles(id: string, roles: string[]): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/users/${id}/roles`), { roles });
  }

  setUserManufacturer(id: string, manufacturer_id: number | null): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/users/${id}/manufacturer`), {
      manufacturer_id,
    });
  }

  listContacts(page = 1): Observable<PageResponse<AdminContactRequest>> {
    return this.api.http.get<PageResponse<AdminContactRequest>>(
      this.api.url(`/v1/admin/contact-requests?page=${page}`),
    );
  }

  patchContactStatus(id: number, status: string): Observable<void> {
    return this.api.http.patch<void>(this.api.url(`/v1/admin/contact-requests/${id}`), {
      status,
    });
  }
}

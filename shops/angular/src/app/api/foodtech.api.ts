import { Injectable, inject } from '@angular/core';
import { Observable } from 'rxjs';

import { ApiClient } from './api-client';
import {
  EquipmentDetail,
  EquipmentListResponse,
  EquipmentWriteBody,
  IdResponse,
  Lookups,
  Manufacturer,
  ManufacturerWriteBody,
  MeResponse,
  MyContactPage,
  TokenResponse,
} from './models';

@Injectable({ providedIn: 'root' })
export class FoodtechApi {
  private readonly api = inject(ApiClient);

  listEquipment(
    params: Record<string, string | number | undefined> = {},
  ): Observable<EquipmentListResponse> {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined && value !== '') {
        query.set(key, String(value));
      }
    }
    const suffix = query.toString() ? `?${query}` : '';
    return this.api.http.get<EquipmentListResponse>(this.api.url(`/v1/equipment${suffix}`));
  }

  getEquipment(key: string): Observable<EquipmentDetail> {
    return this.api.http.get<EquipmentDetail>(
      this.api.url(`/v1/equipment/${encodeURIComponent(key)}`),
    );
  }

  lookups(): Observable<Lookups> {
    return this.api.http.get<Lookups>(this.api.url('/v1/lookups'));
  }

  register(body: {
    email: string;
    password: string;
    first_name: string;
    last_name: string;
    company: string;
  }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/register'), body);
  }

  login(body: { email: string; password: string }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/login'), body);
  }

  logout(): Observable<void> {
    return this.api.http.post<void>(this.api.url('/v1/auth/logout'), {});
  }

  me(): Observable<MeResponse> {
    return this.api.http.get<MeResponse>(this.api.url('/v1/auth/me'));
  }

  createContact(body: {
    equipment_id?: number | null;
    name: string;
    email?: string;
    phone?: string;
    company?: string;
    message?: string;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/contact-requests'), body);
  }

  listMyEquipment(): Observable<EquipmentListResponse> {
    return this.api.http.get<EquipmentListResponse>(this.api.url('/v1/me/equipment'));
  }

  getMyEquipment(id: number): Observable<EquipmentDetail> {
    return this.api.http.get<EquipmentDetail>(this.api.url(`/v1/me/equipment/${id}`));
  }

  createMyEquipment(body: EquipmentWriteBody): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url('/v1/me/equipment'), body);
  }

  updateMyEquipment(id: number, body: EquipmentWriteBody): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/me/equipment/${id}`), body);
  }

  deleteMyEquipment(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/me/equipment/${id}`));
  }

  duplicateMyEquipment(id: number): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url(`/v1/me/equipment/${id}/duplicate`), {});
  }

  addMyEquipmentImage(
    id: number,
    body: { url: string; alt_text?: string; is_primary?: boolean },
  ): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url(`/v1/me/equipment/${id}/images`), body);
  }

  deleteMyEquipmentImage(id: number, imageId: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/me/equipment/${id}/images/${imageId}`));
  }

  uploadMyEquipmentImage(
    id: number,
    file: File,
    isPrimary = false,
  ): Observable<IdResponse & { url?: string }> {
    const body = new FormData();
    body.append('file', file);
    body.append('is_primary', isPrimary ? 'true' : 'false');
    return this.api.http.post<IdResponse & { url?: string }>(
      this.api.url(`/v1/me/equipment/${id}/images/upload`),
      body,
    );
  }

  getMyManufacturer(): Observable<Manufacturer> {
    return this.api.http.get<Manufacturer>(this.api.url('/v1/me/manufacturer'));
  }

  createMyManufacturer(body: ManufacturerWriteBody): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url('/v1/me/manufacturer'), body);
  }

  updateMyManufacturer(body: ManufacturerWriteBody): Observable<void> {
    return this.api.http.put<void>(this.api.url('/v1/me/manufacturer'), body);
  }

  listMyContacts(
    params: Record<string, string | number | undefined> = {},
  ): Observable<MyContactPage> {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined && value !== '') {
        query.set(key, String(value));
      }
    }
    const suffix = query.toString() ? `?${query}` : '';
    return this.api.http.get<MyContactPage>(this.api.url(`/v1/me/contact-requests${suffix}`));
  }

  patchMyContactStatus(id: number, status: string): Observable<void> {
    return this.api.http.patch<void>(this.api.url(`/v1/me/contact-requests/${id}`), { status });
  }
}

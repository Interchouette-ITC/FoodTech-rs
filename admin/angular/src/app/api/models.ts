export interface TokenResponse {
  token: string;
  token_type: string;
  expires_at: string;
}

export interface MeResponse {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  company: string;
  roles: string[];
}

export interface Industry {
  id: number;
  name: string;
  slug: string;
  sort_order: number;
}

export interface EquipmentCategory {
  id: number;
  parent_id: number | null;
  name: string;
  slug: string;
  sort_order: number;
}

export interface Manufacturer {
  id: number;
  name: string;
  country: string | null;
  website: string | null;
  notes: string | null;
  address: string | null;
  contact_person: string | null;
  contact_phone: string | null;
  contact_email: string | null;
}

export interface AdminUser {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  company: string;
  roles: string[];
  manufacturer_id: number | null;
}

export interface PageResponse<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface AdminContactRequest {
  id: number;
  equipment_id: number | null;
  equipment_name: string | null;
  name: string;
  email: string | null;
  phone: string | null;
  company: string | null;
  message: string | null;
  source_url: string | null;
  status: string;
  created_at: string;
}

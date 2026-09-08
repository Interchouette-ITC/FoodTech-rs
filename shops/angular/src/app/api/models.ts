export interface EquipmentListItem {
  id: number;
  slug: string;
  name: string;
  model: string | null;
  short_description: string | null;
  industry_id: number;
  equipment_category_id: number;
  manufacturer_id: number | null;
  industry_name: string;
  category_name: string;
  manufacturer_name: string | null;
  image_url: string;
}

export interface EquipmentListResponse {
  items: EquipmentListItem[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface EquipmentSpec {
  id: number;
  spec_key: string;
  spec_value: string;
  unit: string | null;
  sort_order?: number;
}

export interface EquipmentImage {
  id: number;
  url: string;
  alt_text: string | null;
  is_primary: boolean;
}

export interface EquipmentDetail {
  id: number;
  slug: string;
  name: string;
  model: string | null;
  short_description: string | null;
  description: string | null;
  industry_id: number;
  equipment_category_id: number;
  manufacturer_id: number | null;
  is_published: boolean;
  industry_name: string;
  category_name: string;
  manufacturer_name: string | null;
  manufacturer_website: string | null;
  images: EquipmentImage[];
  specs: EquipmentSpec[];
  end_products?: { id: number; name: string }[];
}

export interface EquipmentWriteBody {
  name: string;
  model?: string;
  short_description?: string;
  description?: string;
  industry_id: number;
  equipment_category_id: number;
  manufacturer_id?: number | null;
  is_published: boolean;
  end_product_ids?: number[];
  specs?: {
    id?: number;
    spec_key: string;
    spec_value: string;
    unit?: string;
    sort_order?: number;
  }[];
  primary_image_id?: number | null;
}

export interface Lookups {
  industries: { id: number; name: string; slug: string }[];
  equipment_categories: { id: number; name: string; slug: string; parent_id: number | null }[];
  manufacturers: { id: number; name: string }[];
}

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
  manufacturer_id: number | null;
  roles: string[];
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

export interface ManufacturerWriteBody {
  name: string;
  country?: string;
  website?: string;
  notes?: string;
  address?: string;
  contact_person?: string;
  contact_phone?: string;
  contact_email?: string;
}

export interface MyContactRequest {
  id: number;
  equipment_id: number | null;
  equipment_name: string | null;
  name: string;
  email: string | null;
  phone: string | null;
  company: string | null;
  message: string | null;
  status: string;
  created_at: string;
  is_my_equipment: boolean;
  is_my_manufacturer: boolean;
}

export interface MyContactPage {
  items: MyContactRequest[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface IdResponse {
  id: number;
}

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
  roles: string[];
}

export interface IdResponse {
  id: number;
}

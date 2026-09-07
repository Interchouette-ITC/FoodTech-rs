//! Public equipment list and detail handlers.

use foodtech_persist::PersistError;
use foodtech_persist::catalog::{
    EquipmentListFilter, EquipmentListItem, EquipmentListPage, EquipmentSort, get_equipment_by_key,
    list_equipment,
};
use serde::Serialize;
use serenade_http::{Request, Response};
use sqlx::PgPool;

use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

/// List item JSON.
#[derive(Debug, Serialize)]
pub struct EquipmentListItemDto {
    /// Id.
    pub id: i32,
    /// Slug.
    pub slug: String,
    /// Name.
    pub name: String,
    /// Model.
    pub model: Option<String>,
    /// Short description.
    pub short_description: Option<String>,
    /// Industry id.
    pub industry_id: i32,
    /// Category id.
    pub equipment_category_id: i32,
    /// Manufacturer id.
    pub manufacturer_id: Option<i32>,
    /// Industry name.
    pub industry_name: String,
    /// Category name.
    pub category_name: String,
    /// Manufacturer name.
    pub manufacturer_name: Option<String>,
    /// Primary image URL.
    pub image_url: String,
}

/// Paginated list JSON.
#[derive(Debug, Serialize)]
pub struct EquipmentListResponse {
    /// Items.
    pub items: Vec<EquipmentListItemDto>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total items.
    pub total_items: i64,
    /// Total pages.
    pub total_pages: i64,
}

/// `GET /v1/equipment`
pub async fn handle_equipment_list(pool: &PgPool, request: &Request) -> Response {
    let filter = match parse_list_filter(request) {
        Ok(filter) => filter,
        Err(message) => return json_error(400, message),
    };
    match list_equipment(pool, filter).await {
        Ok(page) => json_ok(200, &to_list_response(&page)),
        Err(error) => persist_error(&error),
    }
}

/// `GET /v1/equipment/{key}`
pub async fn handle_equipment_detail(pool: &PgPool, key: &str) -> Response {
    match get_equipment_by_key(pool, key).await {
        Ok(Some(detail)) => json_ok(200, &detail),
        Ok(None) => json_error(404, "equipment not found"),
        Err(error) => persist_error(&error),
    }
}

fn parse_list_filter(request: &Request) -> Result<EquipmentListFilter, &'static str> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    let mut industry_id = None;
    let mut equipment_category_id = None;
    let mut manufacturer_id = None;
    let mut q = None;
    let mut page = 1_i64;
    let mut page_size = foodtech_persist::catalog::DEFAULT_PAGE_SIZE;
    let mut sort = EquipmentSort::Name;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = percent_decode(parts.next().unwrap_or(""));
        match key {
            "industry_id" => industry_id = Some(parse_i32(&value)?),
            "equipment_category_id" => equipment_category_id = Some(parse_i32(&value)?),
            "manufacturer_id" => manufacturer_id = Some(parse_i32(&value)?),
            "q" if !value.is_empty() => q = Some(value),
            "page" => page = parse_i64(&value)?,
            "page_size" => page_size = parse_i64(&value)?,
            "sort_by" => {
                sort = match value.as_str() {
                    "name" | "" => EquipmentSort::Name,
                    "newest" => EquipmentSort::Newest,
                    _ => return Err("sort_by must be name or newest"),
                };
            }
            _ => {}
        }
    }
    Ok(EquipmentListFilter {
        industry_id,
        equipment_category_id,
        manufacturer_id,
        q,
        page,
        page_size,
        sort,
    })
}

fn to_list_response(page: &EquipmentListPage) -> EquipmentListResponse {
    EquipmentListResponse {
        items: page.items.iter().map(to_item_dto).collect(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
    }
}

fn to_item_dto(item: &EquipmentListItem) -> EquipmentListItemDto {
    EquipmentListItemDto {
        id: item.id,
        slug: item.slug.clone(),
        name: item.name.clone(),
        model: item.model.clone(),
        short_description: item.short_description.clone(),
        industry_id: item.industry_id,
        equipment_category_id: item.equipment_category_id,
        manufacturer_id: item.manufacturer_id,
        industry_name: item.industry_name.clone(),
        category_name: item.category_name.clone(),
        manufacturer_name: item.manufacturer_name.clone(),
        image_url: item.image_url.clone(),
    }
}

fn parse_i32(value: &str) -> Result<i32, &'static str> {
    value.parse().map_err(|_| "invalid integer query parameter")
}

fn parse_i64(value: &str) -> Result<i64, &'static str> {
    value.parse().map_err(|_| "invalid integer query parameter")
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &input[i + 1..i + 3];
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenade_http::Method;

    #[test]
    fn parse_list_filter_reads_query_header() {
        let request = Request::new(Method::Get, "/v1/equipment").with_header(
            QUERY_STRING_HEADER,
            "page=2&page_size=5&sort_by=newest&q=mix",
        );
        let filter = parse_list_filter(&request).expect("ok");
        assert_eq!(filter.page, 2);
        assert_eq!(filter.page_size, 5);
        assert_eq!(filter.sort, EquipmentSort::Newest);
        assert_eq!(filter.q.as_deref(), Some("mix"));
    }
}

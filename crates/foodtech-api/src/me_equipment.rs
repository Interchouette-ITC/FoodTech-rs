//! Authenticated `/v1/me/equipment` handlers.

use foodtech_persist::PersistError;
use foodtech_persist::catalog::{EquipmentListFilter, EquipmentSort};
use foodtech_persist::me_equipment::{
    EquipmentWrite, ImageWrite, SpecWrite, create_my_equipment, delete_image, delete_my_equipment,
    duplicate_my_equipment, get_my_equipment, insert_image, list_my_equipment, update_my_equipment,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use serenade_security::{TokenInterface, UserInterface, request_token};
use sqlx::PgPool;
use uuid::Uuid;

use crate::equipment::{EquipmentListItemDto, EquipmentListResponse};
use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

/// Write body for create/update.
#[derive(Debug, Deserialize)]
pub struct EquipmentWriteBody {
    /// Name.
    pub name: String,
    /// Model.
    pub model: Option<String>,
    /// Short description.
    pub short_description: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Industry id.
    pub industry_id: i32,
    /// Category id.
    pub equipment_category_id: i32,
    /// Manufacturer id.
    pub manufacturer_id: Option<i32>,
    /// Published flag.
    #[serde(default)]
    pub is_published: bool,
    /// End product ids.
    #[serde(default)]
    pub end_product_ids: Vec<i32>,
    /// Specs.
    #[serde(default)]
    pub specs: Vec<SpecWriteBody>,
    /// Primary image id.
    pub primary_image_id: Option<i32>,
}

/// Spec write row.
#[derive(Debug, Deserialize)]
pub struct SpecWriteBody {
    /// Existing id (ignored; replace-all).
    pub id: Option<i32>,
    /// Key.
    pub spec_key: String,
    /// Value.
    #[serde(default)]
    pub spec_value: String,
    /// Unit.
    pub unit: Option<String>,
    /// Sort order.
    #[serde(default)]
    pub sort_order: i32,
}

/// Image create body (URL reference; no multipart yet).
#[derive(Debug, Deserialize)]
pub struct ImageWriteBody {
    /// URL or path.
    pub url: String,
    /// Alt text.
    pub alt_text: Option<String>,
    /// Primary flag.
    #[serde(default)]
    pub is_primary: bool,
}

/// Created id response.
#[derive(Debug, Serialize)]
pub struct IdResponse {
    /// Id.
    pub id: i32,
}

/// Requires an authenticated user id.
///
/// # Errors
///
/// Returns an HTTP response when unauthenticated.
pub fn require_user_id(request: &Request) -> Result<Uuid, Response> {
    let Some(token) = request_token(request) else {
        return Err(json_error(401, "authentication required"));
    };
    if !token.is_authenticated() {
        return Err(json_error(401, "authentication required"));
    }
    let Some(user) = token.user() else {
        return Err(json_error(401, "authentication required"));
    };
    Uuid::parse_str(UserInterface::user_identifier(user))
        .map_err(|_| json_error(401, "authentication required"))
}

/// `GET /v1/me/equipment`
pub async fn handle_me_equipment_list(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let filter = parse_page_filter(request);
    match list_my_equipment(pool, user_id, filter).await {
        Ok(page) => json_ok(
            200,
            &EquipmentListResponse {
                items: page
                    .items
                    .iter()
                    .map(|item| EquipmentListItemDto {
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
                    })
                    .collect(),
                page: page.page,
                page_size: page.page_size,
                total_items: page.total_items,
                total_pages: page.total_pages(),
            },
        ),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/equipment`
pub async fn handle_me_equipment_create(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: EquipmentWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match validate_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_my_equipment(pool, user_id, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/me/equipment/{id}`
pub async fn handle_me_equipment_get(pool: &PgPool, request: &Request, id: i32) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match get_my_equipment(pool, user_id, id).await {
        Ok(Some(detail)) => json_ok(200, &detail),
        Ok(None) | Err(PersistError::NotFound(_)) => json_error(404, "equipment not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/me/equipment/{id}`
pub async fn handle_me_equipment_update(pool: &PgPool, request: &Request, id: i32) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: EquipmentWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match validate_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_my_equipment(pool, user_id, id, &write).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/me/equipment/{id}`
pub async fn handle_me_equipment_delete(pool: &PgPool, request: &Request, id: i32) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match delete_my_equipment(pool, user_id, id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/equipment/{id}/duplicate`
pub async fn handle_me_equipment_duplicate(pool: &PgPool, request: &Request, id: i32) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match duplicate_my_equipment(pool, user_id, id).await {
        Ok(new_id) => json_ok(201, &IdResponse { id: new_id }),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/equipment/{id}/images`
pub async fn handle_me_equipment_image_add(pool: &PgPool, request: &Request, id: i32) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ImageWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let url = body.url.trim();
    if url.is_empty() || url.len() > 600 {
        return json_error(400, "url is required");
    }
    let image = ImageWrite {
        url: url.to_owned(),
        alt_text: body
            .alt_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        is_primary: body.is_primary,
    };
    match insert_image(pool, user_id, id, &image).await {
        Ok(image_id) => json_ok(201, &IdResponse { id: image_id }),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/me/equipment/{id}/images/{image_id}`
pub async fn handle_me_equipment_image_delete(
    pool: &PgPool,
    request: &Request,
    id: i32,
    image_id: i32,
) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match delete_image(pool, user_id, id, image_id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

fn validate_write(body: &EquipmentWriteBody) -> Result<EquipmentWrite, &'static str> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err("name is required");
    }
    if name.len() > 400 {
        return Err("name is too long");
    }
    Ok(EquipmentWrite {
        name: name.to_owned(),
        model: trim_opt(body.model.as_deref()),
        short_description: trim_opt(body.short_description.as_deref()),
        description: trim_opt(body.description.as_deref()),
        industry_id: body.industry_id,
        equipment_category_id: body.equipment_category_id,
        manufacturer_id: body.manufacturer_id,
        is_published: body.is_published,
        end_product_ids: body.end_product_ids.clone(),
        specs: body
            .specs
            .iter()
            .filter(|s| !s.spec_key.trim().is_empty())
            .map(|s| SpecWrite {
                id: s.id,
                spec_key: s.spec_key.trim().to_owned(),
                spec_value: s.spec_value.clone(),
                unit: trim_opt(s.unit.as_deref()),
                sort_order: s.sort_order,
            })
            .collect(),
        primary_image_id: body.primary_image_id,
    })
}

fn trim_opt(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_page_filter(request: &Request) -> EquipmentListFilter {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    let mut page = 1_i64;
    let mut page_size = foodtech_persist::catalog::DEFAULT_PAGE_SIZE;
    let mut sort = EquipmentSort::Newest;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        match key {
            "page" => {
                if let Ok(parsed) = value.parse() {
                    page = parsed;
                }
            }
            "page_size" => {
                if let Ok(parsed) = value.parse() {
                    page_size = parsed;
                }
            }
            "sort_by" if value == "name" => sort = EquipmentSort::Name,
            "sort_by" if value == "newest" => sort = EquipmentSort::Newest,
            _ => {}
        }
    }
    EquipmentListFilter {
        industry_id: None,
        equipment_category_id: None,
        manufacturer_id: None,
        q: None,
        page,
        page_size,
        sort,
    }
}

fn map_persist(error: PersistError) -> Response {
    match error {
        PersistError::NotFound(message) => json_error(404, &message),
        PersistError::Invalid(message) => json_error(400, &message),
        other => {
            tracing::error!("persist error: {other}");
            json_error(500, "internal error")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_write_requires_name() {
        let body = EquipmentWriteBody {
            name: "  ".into(),
            model: None,
            short_description: None,
            description: None,
            industry_id: 1,
            equipment_category_id: 1,
            manufacturer_id: None,
            is_published: false,
            end_product_ids: vec![],
            specs: vec![],
            primary_image_id: None,
        };
        assert!(validate_write(&body).is_err());
    }
}

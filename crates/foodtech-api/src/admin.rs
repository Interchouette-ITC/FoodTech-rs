//! Admin HTTP handlers (`/v1/admin/*`).

use foodtech_persist::PersistError;
use foodtech_persist::admin::{
    AdminContactPage, AdminUserPage, CategoryWrite, IndustryWrite, ManufacturerWrite,
    create_category, create_industry, create_manufacturer, delete_category, delete_industry,
    delete_manufacturer, get_category, get_contact_request, get_industry, get_manufacturer,
    get_user, list_categories, list_contact_requests, list_industries, list_manufacturers,
    list_users, replace_user_roles, set_user_manufacturer, slugify, update_category,
    update_contact_status, update_industry, update_manufacturer,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use serenade_security::{TokenInterface, UserInterface, request_token};
use sqlx::PgPool;
use uuid::Uuid;

use crate::admin_routes;
use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

const STAFF_ROLES: &[&str] = &["Admin", "Moderator", "Manager"];

/// Requires Admin / Moderator / Manager.
///
/// # Errors
///
/// Returns 401/403 responses.
pub fn require_staff(request: &Request) -> Result<Uuid, Response> {
    let Some(token) = request_token(request) else {
        return Err(json_error(401, "authentication required"));
    };
    if !token.is_authenticated() {
        return Err(json_error(401, "authentication required"));
    }
    let Some(user) = token.user() else {
        return Err(json_error(401, "authentication required"));
    };
    let staff = user
        .roles()
        .iter()
        .any(|role| STAFF_ROLES.iter().any(|allowed| allowed == role));
    if !staff {
        return Err(json_error(403, "staff role required"));
    }
    Uuid::parse_str(UserInterface::user_identifier(user))
        .map_err(|_| json_error(401, "authentication required"))
}

#[derive(Debug, Deserialize)]
struct NamedWriteBody {
    name: String,
    slug: Option<String>,
    #[serde(default)]
    sort_order: i32,
}

#[derive(Debug, Deserialize)]
struct CategoryBody {
    name: String,
    slug: Option<String>,
    parent_id: Option<i32>,
    #[serde(default)]
    sort_order: i32,
}

#[derive(Debug, Deserialize)]
struct ManufacturerBody {
    name: String,
    country: Option<String>,
    website: Option<String>,
    notes: Option<String>,
    address: Option<String>,
    contact_person: Option<String>,
    contact_phone: Option<String>,
    contact_email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RolesBody {
    roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ManufacturerAssignBody {
    manufacturer_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
struct StatusBody {
    status: String,
}

#[derive(Debug, Serialize)]
struct IdResponse {
    id: i32,
}

#[derive(Debug, Serialize)]
struct UserPageResponse {
    items: Vec<foodtech_persist::admin::AdminUser>,
    page: i64,
    page_size: i64,
    total_items: i64,
    total_pages: i64,
}

#[derive(Debug, Serialize)]
struct ContactPageResponse {
    items: Vec<foodtech_persist::admin::AdminContactRequest>,
    page: i64,
    page_size: i64,
    total_items: i64,
    total_pages: i64,
}

macro_rules! staff_or_return {
    ($request:expr) => {
        match require_staff($request) {
            Ok(id) => id,
            Err(resp) => return resp,
        }
    };
}

/// `GET /v1/admin/industries`
pub async fn handle_admin_industries_list(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    match list_industries(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/industries`
pub async fn handle_admin_industries_create(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let body: NamedWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match named_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_industry(pool, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/industries/{id}`
pub async fn handle_admin_industry_get(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    match get_industry(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "industry not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/industries/{id}`
pub async fn handle_admin_industry_update(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    let body: NamedWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match named_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_industry(pool, id, &write).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/industries/{id}`
pub async fn handle_admin_industry_delete(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    match delete_industry(pool, id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/equipment-categories`
pub async fn handle_admin_categories_list(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let parent_id = query_i32(request, "parent_id");
    match list_categories(pool, parent_id).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/equipment-categories`
pub async fn handle_admin_categories_create(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let body: CategoryBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match category_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_category(pool, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/equipment-categories/{id}`
pub async fn handle_admin_category_get(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    match get_category(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "category not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/equipment-categories/{id}`
pub async fn handle_admin_category_update(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    let body: CategoryBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match category_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_category(pool, id, &write).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/equipment-categories/{id}`
pub async fn handle_admin_category_delete(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    match delete_category(pool, id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/manufacturers`
pub async fn handle_admin_manufacturers_list(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    match list_manufacturers(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/manufacturers`
pub async fn handle_admin_manufacturers_create(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let body: ManufacturerBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match manufacturer_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_manufacturer(pool, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/manufacturers/{id}`
pub async fn handle_admin_manufacturer_get(pool: &PgPool, request: &Request, id: i32) -> Response {
    staff_or_return!(request);
    match get_manufacturer(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "manufacturer not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/manufacturers/{id}`
pub async fn handle_admin_manufacturer_update(
    pool: &PgPool,
    request: &Request,
    id: i32,
) -> Response {
    staff_or_return!(request);
    let body: ManufacturerBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match manufacturer_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_manufacturer(pool, id, &write).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/manufacturers/{id}`
pub async fn handle_admin_manufacturer_delete(
    pool: &PgPool,
    request: &Request,
    id: i32,
) -> Response {
    staff_or_return!(request);
    match delete_manufacturer(pool, id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/users`
pub async fn handle_admin_users_list(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let (page, page_size) = page_params(request);
    match list_users(pool, page, page_size).await {
        Ok(page) => json_ok(200, &user_page(&page)),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/users/{id}`
pub async fn handle_admin_user_get(pool: &PgPool, request: &Request, id: Uuid) -> Response {
    staff_or_return!(request);
    match get_user(pool, id).await {
        Ok(Some(user)) => json_ok(200, &user),
        Ok(None) => json_error(404, "user not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/users/{id}/roles`
pub async fn handle_admin_user_roles(pool: &PgPool, request: &Request, id: Uuid) -> Response {
    staff_or_return!(request);
    let body: RolesBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    match replace_user_roles(pool, id, &body.roles).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/users/{id}/manufacturer`
pub async fn handle_admin_user_manufacturer(
    pool: &PgPool,
    request: &Request,
    id: Uuid,
) -> Response {
    staff_or_return!(request);
    let body: ManufacturerAssignBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    match set_user_manufacturer(pool, id, body.manufacturer_id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/contact-requests`
pub async fn handle_admin_contacts_list(pool: &PgPool, request: &Request) -> Response {
    staff_or_return!(request);
    let (page, page_size) = page_params(request);
    let status = query_str(request, "status");
    match list_contact_requests(pool, page, page_size, status.as_deref()).await {
        Ok(page) => json_ok(200, &contact_page(&page)),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/contact-requests/{id}`
pub async fn handle_admin_contact_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    staff_or_return!(request);
    match get_contact_request(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "contact request not found"),
        Err(error) => map_persist(error),
    }
}

/// `PATCH /v1/admin/contact-requests/{id}`
pub async fn handle_admin_contact_patch(pool: &PgPool, request: &Request, id: i64) -> Response {
    staff_or_return!(request);
    let body: StatusBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let status = body.status.trim();
    if status.is_empty() || status.len() > 80 {
        return json_error(400, "status is required");
    }
    match update_contact_status(pool, id, status).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

fn named_write(body: &NamedWriteBody) -> Result<IndustryWrite, &'static str> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err("name is required");
    }
    let slug = body
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| slugify(name), str::to_owned);
    Ok(IndustryWrite {
        name: name.to_owned(),
        slug,
        sort_order: body.sort_order,
    })
}

fn category_write(body: &CategoryBody) -> Result<CategoryWrite, &'static str> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err("name is required");
    }
    let slug = body
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| slugify(name), str::to_owned);
    Ok(CategoryWrite {
        name: name.to_owned(),
        slug,
        parent_id: body.parent_id,
        sort_order: body.sort_order,
    })
}

fn manufacturer_write(body: &ManufacturerBody) -> Result<ManufacturerWrite, &'static str> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err("name is required");
    }
    Ok(ManufacturerWrite {
        name: name.to_owned(),
        country: trim_opt(body.country.as_deref()),
        website: trim_opt(body.website.as_deref()),
        notes: trim_opt(body.notes.as_deref()),
        address: trim_opt(body.address.as_deref()),
        contact_person: trim_opt(body.contact_person.as_deref()),
        contact_phone: trim_opt(body.contact_phone.as_deref()),
        contact_email: trim_opt(body.contact_email.as_deref()),
    })
}

fn trim_opt(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn page_params(request: &Request) -> (i64, i64) {
    (
        query_i32(request, "page").map_or(1, i64::from),
        query_i32(request, "page_size").map_or(12, i64::from),
    )
}

fn query_i32(request: &Request, key: &str) -> Option<i32> {
    query_str(request, key)?.parse().ok()
}

fn query_str(request: &Request, key: &str) -> Option<String> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        if parts.next()? == key {
            return Some(parts.next().unwrap_or("").to_owned());
        }
    }
    None
}

fn user_page(page: &AdminUserPage) -> UserPageResponse {
    UserPageResponse {
        items: page.items.clone(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
    }
}

fn contact_page(page: &AdminContactPage) -> ContactPageResponse {
    ContactPageResponse {
        items: page.items.clone(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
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

/// Dispatches an admin route by name.
pub async fn dispatch_admin(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &std::collections::HashMap<String, String>,
) -> Response {
    match route {
        admin_routes::INDUSTRIES_LIST => handle_admin_industries_list(pool, request).await,
        admin_routes::INDUSTRIES_CREATE => handle_admin_industries_create(pool, request).await,
        admin_routes::INDUSTRY_GET => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_industry_get(pool, request, id).await
        }
        admin_routes::INDUSTRY_UPDATE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_industry_update(pool, request, id).await
        }
        admin_routes::INDUSTRY_DELETE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_industry_delete(pool, request, id).await
        }
        admin_routes::CATEGORIES_LIST => handle_admin_categories_list(pool, request).await,
        admin_routes::CATEGORIES_CREATE => handle_admin_categories_create(pool, request).await,
        admin_routes::CATEGORY_GET => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_category_get(pool, request, id).await
        }
        admin_routes::CATEGORY_UPDATE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_category_update(pool, request, id).await
        }
        admin_routes::CATEGORY_DELETE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_category_delete(pool, request, id).await
        }
        admin_routes::MANUFACTURERS_LIST => handle_admin_manufacturers_list(pool, request).await,
        admin_routes::MANUFACTURERS_CREATE => {
            handle_admin_manufacturers_create(pool, request).await
        }
        admin_routes::MANUFACTURER_GET => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_manufacturer_get(pool, request, id).await
        }
        admin_routes::MANUFACTURER_UPDATE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_manufacturer_update(pool, request, id).await
        }
        admin_routes::MANUFACTURER_DELETE => {
            let Some(id) = param_i32(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_manufacturer_delete(pool, request, id).await
        }
        admin_routes::USERS_LIST => handle_admin_users_list(pool, request).await,
        admin_routes::USER_GET => {
            let Some(id) = param_uuid(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_user_get(pool, request, id).await
        }
        admin_routes::USER_ROLES => {
            let Some(id) = param_uuid(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_user_roles(pool, request, id).await
        }
        admin_routes::USER_MANUFACTURER => {
            let Some(id) = param_uuid(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_user_manufacturer(pool, request, id).await
        }
        admin_routes::CONTACTS_LIST => handle_admin_contacts_list(pool, request).await,
        admin_routes::CONTACT_GET => {
            let Some(id) = param_i64(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_contact_get(pool, request, id).await
        }
        admin_routes::CONTACT_PATCH => {
            let Some(id) = param_i64(params, "id") else {
                return json_error(400, "invalid id");
            };
            handle_admin_contact_patch(pool, request, id).await
        }
        _ => json_error(404, "unknown admin route"),
    }
}

fn param_i32(params: &std::collections::HashMap<String, String>, key: &str) -> Option<i32> {
    params.get(key)?.parse().ok()
}

fn param_i64(params: &std::collections::HashMap<String, String>, key: &str) -> Option<i64> {
    params.get(key)?.parse().ok()
}

fn param_uuid(params: &std::collections::HashMap<String, String>, key: &str) -> Option<Uuid> {
    params.get(key).and_then(|value| value.parse().ok())
}

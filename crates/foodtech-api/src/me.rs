//! Authenticated `/v1/me/manufacturer` and `/v1/me/contact-requests` handlers.

use foodtech_persist::PersistError;
use foodtech_persist::admin::ManufacturerWrite;
use foodtech_persist::me_contacts::{
    MyContactRequest, list_my_contact_requests, update_my_contact_status,
};
use foodtech_persist::me_manufacturer::{
    create_my_manufacturer, get_my_manufacturer, update_my_manufacturer,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use sqlx::PgPool;

use crate::listen::QUERY_STRING_HEADER;
use crate::me_equipment::require_user_id;
use crate::response::{json_error, json_ok};

/// Manufacturer write body.
#[derive(Debug, Deserialize)]
pub struct ManufacturerBody {
    /// Name.
    pub name: String,
    /// Country.
    pub country: Option<String>,
    /// Website.
    pub website: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Address.
    pub address: Option<String>,
    /// Contact person.
    pub contact_person: Option<String>,
    /// Contact phone.
    pub contact_phone: Option<String>,
    /// Contact email.
    pub contact_email: Option<String>,
}

/// Created id.
#[derive(Debug, Serialize)]
pub struct IdResponse {
    /// Id.
    pub id: i32,
}

/// Contact list page.
#[derive(Debug, Serialize)]
pub struct MyContactPageResponse {
    /// Items.
    pub items: Vec<MyContactRequest>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total items.
    pub total_items: i64,
    /// Total pages.
    pub total_pages: i64,
}

/// Status patch body.
#[derive(Debug, Deserialize)]
pub struct StatusBody {
    /// Status.
    pub status: String,
}

/// `GET /v1/me/manufacturer`
pub async fn handle_me_manufacturer_get(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match get_my_manufacturer(pool, user_id).await {
        Ok(Some(mfr)) => json_ok(200, &mfr),
        Ok(None) => json_error(404, "manufacturer not linked"),
        Err(error) => map_persist(&error),
    }
}

/// `POST /v1/me/manufacturer`
pub async fn handle_me_manufacturer_create(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ManufacturerBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match manufacturer_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_my_manufacturer(pool, user_id, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(PersistError::Invalid(message)) if message.contains("already linked") => {
            json_error(409, &message)
        }
        Err(PersistError::Invalid(message)) => json_error(400, &message),
        Err(error) => map_persist(&error),
    }
}

/// `PUT /v1/me/manufacturer`
pub async fn handle_me_manufacturer_update(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ManufacturerBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match manufacturer_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_my_manufacturer(pool, user_id, &write).await {
        Ok(()) => Response::new(204),
        Err(PersistError::NotFound(_)) => json_error(404, "manufacturer not linked"),
        Err(PersistError::Invalid(message)) => json_error(400, &message),
        Err(error) => map_persist(&error),
    }
}

/// `GET /v1/me/contact-requests`
pub async fn handle_me_contacts_list(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let page = query_i64(request, "page").unwrap_or(1);
    let page_size = query_i64(request, "page_size").unwrap_or(12);
    match list_my_contact_requests(pool, user_id, page, page_size).await {
        Ok(page) => {
            let total_pages = page.total_pages();
            json_ok(
                200,
                &MyContactPageResponse {
                    items: page.items,
                    page: page.page,
                    page_size: page.page_size,
                    total_items: page.total_items,
                    total_pages,
                },
            )
        }
        Err(error) => map_persist(&error),
    }
}

/// `PATCH /v1/me/contact-requests/{id}`
pub async fn handle_me_contact_patch(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: StatusBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let status = body.status.trim();
    if !matches!(status, "New" | "InProgress" | "Done" | "Closed" | "Spam") {
        return json_error(400, "invalid status");
    }
    match update_my_contact_status(pool, user_id, id, status).await {
        Ok(()) => Response::new(204),
        Err(PersistError::NotFound(_)) => json_error(404, "contact request not found"),
        Err(error) => map_persist(&error),
    }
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

fn query_i64(request: &Request, key: &str) -> Option<i64> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        if parts.next()? == key {
            return parts.next()?.parse().ok();
        }
    }
    None
}

fn map_persist(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

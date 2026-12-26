//! `POST /v1/contact-requests` handler.

use foodtech_persist::PersistError;
use foodtech_persist::catalog::{NewContactRequest, insert_contact_request};
use serde::{Deserialize, Serialize};
use serenade_http::Response;
use sqlx::PgPool;

use crate::response::{json_error, json_ok};

/// Contact request body.
#[derive(Debug, Deserialize)]
pub struct ContactRequestBody {
    /// Optional equipment id.
    pub equipment_id: Option<i32>,
    /// Contact name.
    pub name: String,
    /// Optional email.
    pub email: Option<String>,
    /// Optional phone.
    pub phone: Option<String>,
    /// Optional company.
    pub company: Option<String>,
    /// Optional message.
    pub message: Option<String>,
    /// Optional source URL.
    pub source_url: Option<String>,
}

/// Created contact id.
#[derive(Debug, Serialize)]
pub struct ContactCreatedResponse {
    /// New row id.
    pub id: i64,
}

/// `POST /v1/contact-requests`
pub async fn handle_contact_create(pool: &PgPool, body: &[u8]) -> Response {
    let req: ContactRequestBody = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let input = match validate_contact(&req) {
        Ok(input) => input,
        Err(message) => return json_error(400, message),
    };
    match insert_contact_request(pool, &input).await {
        Ok(id) => json_ok(201, &ContactCreatedResponse { id }),
        Err(PersistError::NotFound(message)) => json_error(404, &message),
        Err(error) => persist_error(&error),
    }
}

fn validate_contact(req: &ContactRequestBody) -> Result<NewContactRequest, &'static str> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err("name is required");
    }
    if name.len() > 240 {
        return Err("name is too long");
    }
    let email = trim_opt(req.email.as_deref());
    let phone = trim_opt(req.phone.as_deref());
    if email.is_none() && phone.is_none() {
        return Err("email or phone is required");
    }
    if email.as_ref().is_some_and(|mail| !mail.contains('@')) {
        return Err("email is invalid");
    }
    if let Some(ref phone_value) = phone {
        let digits = phone_value.chars().filter(char::is_ascii_digit).count();
        if digits < 5 {
            return Err("phone is invalid");
        }
    }
    let company = trim_opt(req.company.as_deref());
    if company.as_ref().is_some_and(|c| c.len() > 400) {
        return Err("company is too long");
    }
    let message = trim_opt(req.message.as_deref());
    if message.as_ref().is_some_and(|m| m.len() > 800) {
        return Err("message is too long");
    }
    let source_url = trim_opt(req.source_url.as_deref());
    if source_url.as_ref().is_some_and(|s| s.len() > 600) {
        return Err("source_url is too long");
    }
    Ok(NewContactRequest {
        equipment_id: req.equipment_id,
        name: name.to_owned(),
        email,
        phone,
        company,
        message,
        source_url,
    })
}

fn trim_opt(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_requires_contact_channel() {
        let body = ContactRequestBody {
            equipment_id: None,
            name: "Jane".into(),
            email: None,
            phone: None,
            company: None,
            message: None,
            source_url: None,
        };
        assert!(validate_contact(&body).is_err());
    }

    #[test]
    fn validate_rejects_invalid_email() {
        let body = ContactRequestBody {
            equipment_id: None,
            name: "Jane".into(),
            email: Some("not-an-email".into()),
            phone: None,
            company: None,
            message: None,
            source_url: None,
        };
        assert!(matches!(validate_contact(&body), Err("email is invalid")));
    }
}

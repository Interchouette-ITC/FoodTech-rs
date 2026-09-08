//! HTTP API library for FoodTech-rs (Serenade front + Actix listen).

mod admin;
mod admin_routes;
mod auth;
mod contact;
mod equipment;
mod health;
mod http_front;
mod listen;
mod lookups;
mod me;
mod me_equipment;
mod me_routes;
mod openapi;
mod response;
mod upload;

pub use health::{HealthResponse, health_json_body};
pub use http_front::{BIND_ENV, DEFAULT_BIND, bind_address, foodtech_http_kernel, product_root};
pub use listen::{QUERY_STRING_HEADER, app_with_query, listen_with_query};
pub use openapi::{openapi_document, openapi_json_bytes, openapi_json_response};
pub use upload::{UploadState, ensure_uploads_dir};

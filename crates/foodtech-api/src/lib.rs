//! HTTP API library for FoodTech-rs (Serenade front + Actix listen).

mod auth;
mod health;
mod http_front;

pub use health::{HealthResponse, health_json_body};
pub use http_front::{BIND_ENV, DEFAULT_BIND, bind_address, foodtech_http_kernel, product_root};

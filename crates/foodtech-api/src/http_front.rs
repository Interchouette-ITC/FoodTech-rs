//! Serenade `AsyncHttpKernel` front for FoodTech-rs.

use std::path::PathBuf;
use std::sync::Arc;

use serenade_http::{
    AsyncHttpKernel, Method, Request, Response, Route, RouteCollection, UrlMatcher, box_future,
};

use crate::health::health_json_body;

/// Environment variable for the API listen address.
pub const BIND_ENV: &str = "FOODTECH_BIND";

/// Default bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8080";

const HEALTHZ_ROUTE: &str = "healthz";

/// Resolves the listen address from [`BIND_ENV`] or [`DEFAULT_BIND`].
#[must_use]
pub fn bind_address() -> String {
    std::env::var(BIND_ENV).unwrap_or_else(|_| DEFAULT_BIND.to_owned())
}

/// Product root (repo root when run via `cargo run -p foodtech-api`).
#[must_use]
pub fn product_root() -> PathBuf {
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        return PathBuf::from(manifest)
            .parent()
            .and_then(std::path::Path::parent)
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Builds the Serenade HTTP kernel with `GET /healthz`.
#[must_use]
pub fn foodtech_http_kernel() -> AsyncHttpKernel {
    let matcher = Arc::new(build_matcher());
    AsyncHttpKernel::from_async_fn(move |request: &mut Request| {
        let matcher = Arc::clone(&matcher);
        let method = request.method();
        let path = request.path().to_owned();
        box_future(async move { dispatch(&matcher, method, &path) })
    })
}

fn build_matcher() -> UrlMatcher {
    let mut collection = RouteCollection::new();
    collection
        .add(Route::with_method(HEALTHZ_ROUTE, "/healthz", Method::Get))
        .expect("healthz route");
    UrlMatcher::new(collection)
}

fn dispatch(
    matcher: &UrlMatcher,
    method: Method,
    path: &str,
) -> Result<Response, serenade_http::HttpError> {
    let hit = matcher.match_request(method, path)?;
    match hit.route_name() {
        HEALTHZ_ROUTE => Ok(healthz_response()),
        other => Ok(Response::text(404, format!("no handler for route {other}"))),
    }
}

fn healthz_response() -> Response {
    Response::new(200)
        .with_header("content-type", "application/json")
        .with_body(health_json_body())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test as actix_test;
    use actix_web::web;
    use serenade_http_actix::dispatch_async;

    use crate::health::HealthResponse;

    #[tokio::test]
    async fn healthz_via_serenade_kernel() {
        let kernel = web::Data::new(foodtech_http_kernel());
        let app = actix_test::init_service(serenade_http_actix::app(kernel)).await;
        let req = actix_test::TestRequest::get().uri("/healthz").to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body = actix_test::read_body(resp).await;
        let parsed: HealthResponse = serde_json::from_slice(&body).expect("json");
        assert_eq!(parsed.status, "ok");
        assert_eq!(parsed.product, "FoodTech-rs");
    }

    #[tokio::test]
    async fn dispatch_async_healthz() {
        let kernel = foodtech_http_kernel();
        let req = actix_test::TestRequest::get()
            .uri("/healthz")
            .to_http_request();
        let resp = dispatch_async(&kernel, &req, web::Bytes::new()).await;
        assert_eq!(resp.status(), 200);
    }
}

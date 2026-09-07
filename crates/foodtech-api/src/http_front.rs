//! Serenade `AsyncHttpKernel` front for FoodTech-rs.

use std::path::PathBuf;
use std::sync::Arc;

use serenade_http::{
    AsyncHttpKernel, Method, Request, Response, Route, RouteCollection, UrlMatcher, box_future,
};
use sqlx::PgPool;

use crate::auth::{attach_bearer, handle_login, handle_logout, handle_me, handle_register};
use crate::health::health_json_body;

/// Environment variable for the API listen address.
pub const BIND_ENV: &str = "FOODTECH_BIND";

/// Default bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8080";

const HEALTHZ_ROUTE: &str = "healthz";
const AUTH_REGISTER_ROUTE: &str = "auth_register";
const AUTH_LOGIN_ROUTE: &str = "auth_login";
const AUTH_LOGOUT_ROUTE: &str = "auth_logout";
const AUTH_ME_ROUTE: &str = "auth_me";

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

/// Builds the Serenade HTTP kernel with health and auth routes.
#[must_use]
pub fn foodtech_http_kernel(pool: PgPool) -> AsyncHttpKernel {
    let matcher = Arc::new(build_matcher());
    let pool = Arc::new(pool);
    AsyncHttpKernel::from_async_fn(move |request: &mut Request| {
        let matcher = Arc::clone(&matcher);
        let pool = Arc::clone(&pool);
        let method = request.method();
        let path = request.path().to_owned();
        let body = request.body().to_vec();
        let auth_header = request.headers().get("authorization").map(str::to_owned);
        box_future(async move {
            let mut request = Request::new(method, path);
            if let Some(value) = auth_header {
                request = request.with_header("authorization", value);
            }
            request = request.with_body(body);
            dispatch(&matcher, &pool, &mut request).await
        })
    })
}

fn build_matcher() -> UrlMatcher {
    let mut collection = RouteCollection::new();
    collection
        .add(Route::with_method(HEALTHZ_ROUTE, "/healthz", Method::Get))
        .expect("healthz route");
    collection
        .add(Route::with_method(
            AUTH_REGISTER_ROUTE,
            "/v1/auth/register",
            Method::Post,
        ))
        .expect("auth register route");
    collection
        .add(Route::with_method(
            AUTH_LOGIN_ROUTE,
            "/v1/auth/login",
            Method::Post,
        ))
        .expect("auth login route");
    collection
        .add(Route::with_method(
            AUTH_LOGOUT_ROUTE,
            "/v1/auth/logout",
            Method::Post,
        ))
        .expect("auth logout route");
    collection
        .add(Route::with_method(
            AUTH_ME_ROUTE,
            "/v1/auth/me",
            Method::Get,
        ))
        .expect("auth me route");
    UrlMatcher::new(collection)
}

async fn dispatch(
    matcher: &UrlMatcher,
    pool: &PgPool,
    request: &mut Request,
) -> Result<Response, serenade_http::HttpError> {
    attach_bearer(pool, request).await;
    let hit = matcher.match_request(request.method(), request.path())?;
    match hit.route_name() {
        HEALTHZ_ROUTE => Ok(healthz_response()),
        AUTH_REGISTER_ROUTE => Ok(handle_register(pool, request.body()).await),
        AUTH_LOGIN_ROUTE => Ok(handle_login(pool, request.body()).await),
        AUTH_LOGOUT_ROUTE => Ok(handle_logout(pool, request).await),
        AUTH_ME_ROUTE => Ok(handle_me(pool, request).await),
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
    use sqlx::postgres::PgPoolOptions;

    use crate::health::HealthResponse;

    fn test_pool() -> PgPool {
        PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy("postgres://foodtech:foodtech@127.0.0.1:5433/foodtech")
            .expect("lazy pool")
    }

    #[tokio::test]
    async fn healthz_via_serenade_kernel() {
        let kernel = web::Data::new(foodtech_http_kernel(test_pool()));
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
        let kernel = foodtech_http_kernel(test_pool());
        let req = actix_test::TestRequest::get()
            .uri("/healthz")
            .to_http_request();
        let resp = dispatch_async(&kernel, &req, web::Bytes::new()).await;
        assert_eq!(resp.status(), 200);
    }
}

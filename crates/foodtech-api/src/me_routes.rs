//! Extra authenticated `/v1/me/*` routes (manufacturer + contact requests).

use serenade_http::{Method, Route, RouteCollection};

/// Registers manufacturer and contact-request me routes.
pub fn register_routes(collection: &mut RouteCollection) {
    add(
        collection,
        "me_manufacturer_get",
        "/v1/me/manufacturer",
        Method::Get,
    );
    add(
        collection,
        "me_manufacturer_create",
        "/v1/me/manufacturer",
        Method::Post,
    );
    add(
        collection,
        "me_manufacturer_update",
        "/v1/me/manufacturer",
        Method::Put,
    );
    add(
        collection,
        "me_contacts_list",
        "/v1/me/contact-requests",
        Method::Get,
    );
    add(
        collection,
        "me_contact_patch",
        "/v1/me/contact-requests/{id}",
        Method::Patch,
    );
}

fn add(collection: &mut RouteCollection, name: &str, path: &str, method: Method) {
    collection
        .add(Route::with_method(name, path, method))
        .unwrap_or_else(|error| panic!("failed to register route {name}: {error}"));
}

//! Admin route registration helpers for the HTTP front.

use serenade_http::{Method, Route, RouteCollection};

/// Industries list.
pub const INDUSTRIES_LIST: &str = "admin_industries_list";
/// Industries create.
pub const INDUSTRIES_CREATE: &str = "admin_industries_create";
/// Industry get.
pub const INDUSTRY_GET: &str = "admin_industry_get";
/// Industry update.
pub const INDUSTRY_UPDATE: &str = "admin_industry_update";
/// Industry delete.
pub const INDUSTRY_DELETE: &str = "admin_industry_delete";
/// Categories list.
pub const CATEGORIES_LIST: &str = "admin_categories_list";
/// Categories create.
pub const CATEGORIES_CREATE: &str = "admin_categories_create";
/// Category get.
pub const CATEGORY_GET: &str = "admin_category_get";
/// Category update.
pub const CATEGORY_UPDATE: &str = "admin_category_update";
/// Category delete.
pub const CATEGORY_DELETE: &str = "admin_category_delete";
/// Manufacturers list.
pub const MANUFACTURERS_LIST: &str = "admin_manufacturers_list";
/// Manufacturers create.
pub const MANUFACTURERS_CREATE: &str = "admin_manufacturers_create";
/// Manufacturer get.
pub const MANUFACTURER_GET: &str = "admin_manufacturer_get";
/// Manufacturer update.
pub const MANUFACTURER_UPDATE: &str = "admin_manufacturer_update";
/// Manufacturer delete.
pub const MANUFACTURER_DELETE: &str = "admin_manufacturer_delete";
/// Users list.
pub const USERS_LIST: &str = "admin_users_list";
/// User get.
pub const USER_GET: &str = "admin_user_get";
/// User roles.
pub const USER_ROLES: &str = "admin_user_roles";
/// User manufacturer.
pub const USER_MANUFACTURER: &str = "admin_user_manufacturer";
/// Contacts list.
pub const CONTACTS_LIST: &str = "admin_contacts_list";
/// Contact get.
pub const CONTACT_GET: &str = "admin_contact_get";
/// Contact patch.
pub const CONTACT_PATCH: &str = "admin_contact_patch";

const ROUTES: &[(&str, &str, Method)] = &[
    (INDUSTRIES_LIST, "/v1/admin/industries", Method::Get),
    (INDUSTRIES_CREATE, "/v1/admin/industries", Method::Post),
    (INDUSTRY_GET, "/v1/admin/industries/{id}", Method::Get),
    (INDUSTRY_UPDATE, "/v1/admin/industries/{id}", Method::Put),
    (INDUSTRY_DELETE, "/v1/admin/industries/{id}", Method::Delete),
    (
        CATEGORIES_LIST,
        "/v1/admin/equipment-categories",
        Method::Get,
    ),
    (
        CATEGORIES_CREATE,
        "/v1/admin/equipment-categories",
        Method::Post,
    ),
    (
        CATEGORY_GET,
        "/v1/admin/equipment-categories/{id}",
        Method::Get,
    ),
    (
        CATEGORY_UPDATE,
        "/v1/admin/equipment-categories/{id}",
        Method::Put,
    ),
    (
        CATEGORY_DELETE,
        "/v1/admin/equipment-categories/{id}",
        Method::Delete,
    ),
    (MANUFACTURERS_LIST, "/v1/admin/manufacturers", Method::Get),
    (
        MANUFACTURERS_CREATE,
        "/v1/admin/manufacturers",
        Method::Post,
    ),
    (
        MANUFACTURER_GET,
        "/v1/admin/manufacturers/{id}",
        Method::Get,
    ),
    (
        MANUFACTURER_UPDATE,
        "/v1/admin/manufacturers/{id}",
        Method::Put,
    ),
    (
        MANUFACTURER_DELETE,
        "/v1/admin/manufacturers/{id}",
        Method::Delete,
    ),
    (USERS_LIST, "/v1/admin/users", Method::Get),
    (USER_ROLES, "/v1/admin/users/{id}/roles", Method::Put),
    (
        USER_MANUFACTURER,
        "/v1/admin/users/{id}/manufacturer",
        Method::Put,
    ),
    (USER_GET, "/v1/admin/users/{id}", Method::Get),
    (CONTACTS_LIST, "/v1/admin/contact-requests", Method::Get),
    (CONTACT_GET, "/v1/admin/contact-requests/{id}", Method::Get),
    (
        CONTACT_PATCH,
        "/v1/admin/contact-requests/{id}",
        Method::Patch,
    ),
];

/// Registers all `/v1/admin/*` routes.
pub fn register_routes(collection: &mut RouteCollection) {
    for &(name, path, method) in ROUTES {
        collection
            .add(Route::with_method(name, path, method))
            .unwrap_or_else(|error| panic!("failed to register route {name}: {error}"));
    }
}

//! `GET /v1/lookups` handler.

use foodtech_domain::{EndProduct, EquipmentCategory, Industry};
use foodtech_persist::PersistError;
use foodtech_persist::catalog::{ManufacturerLookup, load_lookups};
use serde::Serialize;
use serenade_http::Response;
use sqlx::PgPool;

use crate::response::{json_error, json_ok};

/// Lookups JSON payload.
#[derive(Debug, Serialize)]
pub struct LookupsResponse {
    /// Industries.
    pub industries: Vec<Industry>,
    /// Categories.
    pub equipment_categories: Vec<EquipmentCategory>,
    /// Manufacturers (id + name).
    pub manufacturers: Vec<ManufacturerLookupDto>,
    /// End products.
    pub end_products: Vec<EndProduct>,
}

/// Public manufacturer row.
#[derive(Debug, Serialize)]
pub struct ManufacturerLookupDto {
    /// Id.
    pub id: i32,
    /// Name.
    pub name: String,
}

/// `GET /v1/lookups`
pub async fn handle_lookups(pool: &PgPool) -> Response {
    match load_lookups(pool).await {
        Ok(lookups) => json_ok(
            200,
            &LookupsResponse {
                industries: lookups.industries,
                equipment_categories: lookups.equipment_categories,
                manufacturers: lookups.manufacturers.into_iter().map(to_mfr_dto).collect(),
                end_products: lookups.end_products,
            },
        ),
        Err(error) => persist_error(&error),
    }
}

fn to_mfr_dto(row: ManufacturerLookup) -> ManufacturerLookupDto {
    ManufacturerLookupDto {
        id: row.id,
        name: row.name,
    }
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

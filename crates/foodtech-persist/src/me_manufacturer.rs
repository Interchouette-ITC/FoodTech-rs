//! Owner-scoped manufacturer profile (`/v1/me/manufacturer`).

use foodtech_domain::Manufacturer;
use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::admin::{ManufacturerWrite, get_manufacturer, update_manufacturer};

/// Returns the user's linked manufacturer id.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn user_manufacturer_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<i32>, PersistError> {
    let row: Option<(Option<i32>,)> =
        sqlx::query_as("SELECT manufacturer_id FROM app_user WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.and_then(|value| value.0))
}

/// Loads the manufacturer linked to `user_id`.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_my_manufacturer(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Manufacturer>, PersistError> {
    let Some(id) = user_manufacturer_id(pool, user_id).await? else {
        return Ok(None);
    };
    get_manufacturer(pool, id).await
}

/// Creates a manufacturer and links it to `user_id`.
///
/// # Errors
///
/// Returns [`PersistError::Invalid`] when the user already has a manufacturer,
/// or [`PersistError::Sqlx`] on insert failure.
pub async fn create_my_manufacturer(
    pool: &PgPool,
    user_id: Uuid,
    write: &ManufacturerWrite,
) -> Result<i32, PersistError> {
    if user_manufacturer_id(pool, user_id).await?.is_some() {
        return Err(PersistError::Invalid(
            "manufacturer already linked".to_owned(),
        ));
    }
    let name_taken: (i64,) =
        sqlx::query_as("SELECT COUNT(*)::bigint FROM manufacturer WHERE lower(name) = lower($1)")
            .bind(&write.name)
            .fetch_one(pool)
            .await?;
    if name_taken.0 > 0 {
        return Err(PersistError::Invalid(
            "manufacturer name already exists".to_owned(),
        ));
    }
    let mut tx = pool.begin().await?;
    let id: (i32,) = sqlx::query_as(
        "INSERT INTO manufacturer
            (name, country, website, notes, address, contact_person, contact_phone, contact_email)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING id",
    )
    .bind(&write.name)
    .bind(&write.country)
    .bind(&write.website)
    .bind(&write.notes)
    .bind(&write.address)
    .bind(&write.contact_person)
    .bind(&write.contact_phone)
    .bind(&write.contact_email)
    .fetch_one(&mut *tx)
    .await?;
    let updated = sqlx::query(
        "UPDATE app_user SET manufacturer_id = $1 WHERE id = $2 AND manufacturer_id IS NULL",
    )
    .bind(id.0)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(PersistError::Invalid(
            "manufacturer already linked".to_owned(),
        ));
    }
    tx.commit().await?;
    Ok(id.0)
}

/// Updates the manufacturer linked to `user_id`.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when unlinked, or SQL errors.
pub async fn update_my_manufacturer(
    pool: &PgPool,
    user_id: Uuid,
    write: &ManufacturerWrite,
) -> Result<(), PersistError> {
    let Some(id) = user_manufacturer_id(pool, user_id).await? else {
        return Err(PersistError::NotFound("manufacturer not linked".to_owned()));
    };
    let name_taken: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM manufacturer
         WHERE lower(name) = lower($1) AND id <> $2",
    )
    .bind(&write.name)
    .bind(id)
    .fetch_one(pool)
    .await?;
    if name_taken.0 > 0 {
        return Err(PersistError::Invalid(
            "manufacturer name already exists".to_owned(),
        ));
    }
    update_manufacturer(pool, id, write).await
}

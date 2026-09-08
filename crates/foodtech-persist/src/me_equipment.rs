//! Owner-scoped equipment CRUD (authenticated `/v1/me/equipment`).

use foodtech_domain::{EndProduct, EquipmentImage, EquipmentSpec};
use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::catalog::{
    EquipmentDetail, EquipmentListFilter, EquipmentListItem, EquipmentListPage, EquipmentSort,
};

/// Spec row for create/update replace.
#[derive(Debug, Clone)]
pub struct SpecWrite {
    /// Existing id when updating.
    pub id: Option<i32>,
    /// Spec key.
    pub spec_key: String,
    /// Spec value.
    pub spec_value: String,
    /// Optional unit.
    pub unit: Option<String>,
    /// Sort order.
    pub sort_order: i32,
}

/// Header + nested writes for create/update.
#[derive(Debug, Clone)]
pub struct EquipmentWrite {
    /// Name.
    pub name: String,
    /// Model.
    pub model: Option<String>,
    /// Short description.
    pub short_description: Option<String>,
    /// Long description.
    pub description: Option<String>,
    /// Industry id.
    pub industry_id: i32,
    /// Category id.
    pub equipment_category_id: i32,
    /// Manufacturer id.
    pub manufacturer_id: Option<i32>,
    /// Published flag.
    pub is_published: bool,
    /// End product ids (replace on write).
    pub end_product_ids: Vec<i32>,
    /// Specs (replace on write).
    pub specs: Vec<SpecWrite>,
    /// Optional primary image id (update only).
    pub primary_image_id: Option<i32>,
}

/// Image insert input.
#[derive(Debug, Clone)]
pub struct ImageWrite {
    /// Public URL/path.
    pub url: String,
    /// Alt text.
    pub alt_text: Option<String>,
    /// Primary flag.
    pub is_primary: bool,
}

/// Lists equipment owned by `user_id` (published or not).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    filter: EquipmentListFilter,
) -> Result<EquipmentListPage, PersistError> {
    let filter = filter.normalized();
    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM equipment e
         WHERE e.created_by_user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    let order_newest = matches!(filter.sort, EquipmentSort::Newest);
    let rows: Vec<MyListRow> = sqlx::query_as(
        "SELECT e.id, e.slug, e.name, e.model, e.short_description,
                e.industry_id, e.equipment_category_id, e.manufacturer_id,
                i.name AS industry_name, c.name AS category_name, m.name AS manufacturer_name,
                (
                    SELECT img.url FROM equipment_image img
                    WHERE img.equipment_id = e.id
                    ORDER BY img.is_primary DESC, img.sort_order ASC, img.id ASC
                    LIMIT 1
                ) AS image_url
         FROM equipment e
         INNER JOIN industry i ON i.id = e.industry_id
         INNER JOIN equipment_category c ON c.id = e.equipment_category_id
         LEFT JOIN manufacturer m ON m.id = e.manufacturer_id
         WHERE e.created_by_user_id = $1
         ORDER BY
           CASE WHEN $2 THEN e.created_at END DESC NULLS LAST,
           e.name ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(user_id)
    .bind(order_newest)
    .bind(filter.page_size)
    .bind(filter.offset())
    .fetch_all(pool)
    .await?;

    Ok(EquipmentListPage {
        items: rows.into_iter().map(EquipmentListItem::from).collect(),
        page: filter.page,
        page_size: filter.page_size,
        total_items: total.0,
    })
}

#[derive(sqlx::FromRow)]
struct MyListRow {
    id: i32,
    slug: String,
    name: String,
    model: Option<String>,
    short_description: Option<String>,
    industry_id: i32,
    equipment_category_id: i32,
    manufacturer_id: Option<i32>,
    industry_name: String,
    category_name: String,
    manufacturer_name: Option<String>,
    image_url: Option<String>,
}

impl From<MyListRow> for EquipmentListItem {
    fn from(row: MyListRow) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            name: row.name,
            model: row.model,
            short_description: row.short_description,
            industry_id: row.industry_id,
            equipment_category_id: row.equipment_category_id,
            manufacturer_id: row.manufacturer_id,
            industry_name: row.industry_name,
            category_name: row.category_name,
            manufacturer_name: row.manufacturer_name,
            image_url: row
                .image_url
                .unwrap_or_else(|| "/images/no-image.png".to_owned()),
        }
    }
}

/// Loads owned equipment detail (unpublished allowed).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    id: i32,
) -> Result<Option<EquipmentDetail>, PersistError> {
    ensure_owner(pool, user_id, id).await?;
    load_detail(pool, id).await
}

/// Creates equipment for `user_id`.
///
/// # Errors
///
/// Returns [`PersistError`] on validation FK or SQL failure.
pub async fn create_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    input: &EquipmentWrite,
) -> Result<i32, PersistError> {
    validate_fks(pool, input).await?;
    let slug = unique_slug(pool, &slugify(&input.name)).await?;
    let mut tx = pool.begin().await?;
    let id: (i32,) = sqlx::query_as(
        "INSERT INTO equipment
            (name, slug, created_by_user_id, model, short_description, description,
             industry_id, equipment_category_id, manufacturer_id, is_published)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
         RETURNING id",
    )
    .bind(&input.name)
    .bind(&slug)
    .bind(user_id)
    .bind(&input.model)
    .bind(&input.short_description)
    .bind(&input.description)
    .bind(input.industry_id)
    .bind(input.equipment_category_id)
    .bind(input.manufacturer_id)
    .bind(input.is_published)
    .fetch_one(&mut *tx)
    .await?;
    replace_specs(&mut tx, id.0, &input.specs).await?;
    replace_end_products(&mut tx, id.0, &input.end_product_ids).await?;
    tx.commit().await?;
    Ok(id.0)
}

/// Updates owned equipment.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] or SQL errors.
pub async fn update_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    id: i32,
    input: &EquipmentWrite,
) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, id).await?;
    validate_fks(pool, input).await?;
    let mut tx = pool.begin().await?;
    let current_name: (String,) = sqlx::query_as("SELECT name FROM equipment WHERE id = $1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let slug = if current_name.0 == input.name {
        let row: (String,) = sqlx::query_as("SELECT slug FROM equipment WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        row.0
    } else {
        unique_slug_excluding(pool, &slugify(&input.name), id).await?
    };
    let result = sqlx::query(
        "UPDATE equipment SET
            name = $1, slug = $2, model = $3, short_description = $4, description = $5,
            industry_id = $6, equipment_category_id = $7, manufacturer_id = $8,
            is_published = $9, updated_at = NOW()
         WHERE id = $10 AND created_by_user_id = $11",
    )
    .bind(&input.name)
    .bind(&slug)
    .bind(&input.model)
    .bind(&input.short_description)
    .bind(&input.description)
    .bind(input.industry_id)
    .bind(input.equipment_category_id)
    .bind(input.manufacturer_id)
    .bind(input.is_published)
    .bind(id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("equipment not found".to_owned()));
    }
    replace_specs(&mut tx, id, &input.specs).await?;
    replace_end_products(&mut tx, id, &input.end_product_ids).await?;
    if let Some(image_id) = input.primary_image_id {
        set_primary_image(&mut tx, id, image_id).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Deletes owned equipment.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    id: i32,
) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, id).await?;
    let result = sqlx::query("DELETE FROM equipment WHERE id = $1 AND created_by_user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("equipment not found".to_owned()));
    }
    Ok(())
}

/// Duplicates owned equipment (specs + images; not end products).
///
/// # Errors
///
/// Returns [`PersistError`] on missing source or SQL failure.
pub async fn duplicate_my_equipment(
    pool: &PgPool,
    user_id: Uuid,
    id: i32,
) -> Result<i32, PersistError> {
    let Some(source) = get_my_equipment(pool, user_id, id).await? else {
        return Err(PersistError::NotFound("equipment not found".to_owned()));
    };
    let copy_name = format!("{} (copy)", source.name);
    let write = EquipmentWrite {
        name: copy_name,
        model: source.model.clone(),
        short_description: source.short_description.clone(),
        description: source.description.clone(),
        industry_id: source.industry_id,
        equipment_category_id: source.equipment_category_id,
        manufacturer_id: source.manufacturer_id,
        is_published: false,
        end_product_ids: vec![],
        specs: source
            .specs
            .iter()
            .map(|s| SpecWrite {
                id: None,
                spec_key: s.spec_key.clone(),
                spec_value: s.spec_value.clone(),
                unit: s.unit.clone(),
                sort_order: s.sort_order,
            })
            .collect(),
        primary_image_id: None,
    };
    let new_id = create_my_equipment(pool, user_id, &write).await?;
    for image in &source.images {
        insert_image(
            pool,
            user_id,
            new_id,
            &ImageWrite {
                url: image.url.clone(),
                alt_text: image.alt_text.clone(),
                is_primary: image.is_primary,
            },
        )
        .await?;
    }
    Ok(new_id)
}

/// Adds an image to owned equipment.
///
/// # Errors
///
/// Returns [`PersistError`] on ownership or SQL failure.
pub async fn insert_image(
    pool: &PgPool,
    user_id: Uuid,
    equipment_id: i32,
    image: &ImageWrite,
) -> Result<i32, PersistError> {
    ensure_owner(pool, user_id, equipment_id).await?;
    let mut tx = pool.begin().await?;
    if image.is_primary {
        sqlx::query("UPDATE equipment_image SET is_primary = FALSE WHERE equipment_id = $1")
            .bind(equipment_id)
            .execute(&mut *tx)
            .await?;
    }
    let sort: (i32,) = sqlx::query_as(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM equipment_image WHERE equipment_id = $1",
    )
    .bind(equipment_id)
    .fetch_one(&mut *tx)
    .await?;
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO equipment_image (equipment_id, url, alt_text, is_primary, sort_order)
         VALUES ($1,$2,$3,$4,$5) RETURNING id",
    )
    .bind(equipment_id)
    .bind(&image.url)
    .bind(&image.alt_text)
    .bind(image.is_primary)
    .bind(sort.0)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.0)
}

/// Deletes an image on owned equipment.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_image(
    pool: &PgPool,
    user_id: Uuid,
    equipment_id: i32,
    image_id: i32,
) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, equipment_id).await?;
    let result = sqlx::query("DELETE FROM equipment_image WHERE id = $1 AND equipment_id = $2")
        .bind(image_id)
        .bind(equipment_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("image not found".to_owned()));
    }
    Ok(())
}

async fn ensure_owner(pool: &PgPool, user_id: Uuid, id: i32) -> Result<(), PersistError> {
    let row: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM equipment WHERE id = $1 AND created_by_user_id = $2")
            .bind(id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if row.is_none() {
        return Err(PersistError::NotFound("equipment not found".to_owned()));
    }
    Ok(())
}

async fn validate_fks(pool: &PgPool, input: &EquipmentWrite) -> Result<(), PersistError> {
    let industry: Option<(i32,)> = sqlx::query_as("SELECT id FROM industry WHERE id = $1")
        .bind(input.industry_id)
        .fetch_optional(pool)
        .await?;
    if industry.is_none() {
        return Err(PersistError::Invalid("industry not found".to_owned()));
    }
    let category: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM equipment_category WHERE id = $1")
            .bind(input.equipment_category_id)
            .fetch_optional(pool)
            .await?;
    if category.is_none() {
        return Err(PersistError::Invalid(
            "equipment_category not found".to_owned(),
        ));
    }
    if let Some(mfr) = input.manufacturer_id {
        let row: Option<(i32,)> = sqlx::query_as("SELECT id FROM manufacturer WHERE id = $1")
            .bind(mfr)
            .fetch_optional(pool)
            .await?;
        if row.is_none() {
            return Err(PersistError::Invalid("manufacturer not found".to_owned()));
        }
    }
    Ok(())
}

async fn replace_specs(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    equipment_id: i32,
    specs: &[SpecWrite],
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM equipment_spec WHERE equipment_id = $1")
        .bind(equipment_id)
        .execute(&mut **tx)
        .await?;
    for (idx, spec) in specs.iter().enumerate() {
        if spec.spec_key.trim().is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO equipment_spec (equipment_id, spec_key, spec_value, unit, sort_order)
             VALUES ($1,$2,$3,$4,$5)",
        )
        .bind(equipment_id)
        .bind(spec.spec_key.trim())
        .bind(&spec.spec_value)
        .bind(&spec.unit)
        .bind(if spec.sort_order == 0 {
            i32::try_from(idx).unwrap_or(0)
        } else {
            spec.sort_order
        })
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn replace_end_products(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    equipment_id: i32,
    ids: &[i32],
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM equipment_end_product WHERE equipment_id = $1")
        .bind(equipment_id)
        .execute(&mut **tx)
        .await?;
    for end_product_id in ids {
        sqlx::query(
            "INSERT INTO equipment_end_product (equipment_id, end_product_id)
             VALUES ($1,$2) ON CONFLICT DO NOTHING",
        )
        .bind(equipment_id)
        .bind(end_product_id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn set_primary_image(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    equipment_id: i32,
    image_id: i32,
) -> Result<(), PersistError> {
    let owned: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM equipment_image WHERE id = $1 AND equipment_id = $2")
            .bind(image_id)
            .bind(equipment_id)
            .fetch_optional(&mut **tx)
            .await?;
    if owned.is_none() {
        return Err(PersistError::NotFound("image not found".to_owned()));
    }
    sqlx::query("UPDATE equipment_image SET is_primary = FALSE WHERE equipment_id = $1")
        .bind(equipment_id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("UPDATE equipment_image SET is_primary = TRUE WHERE id = $1")
        .bind(image_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn load_detail(pool: &PgPool, id: i32) -> Result<Option<EquipmentDetail>, PersistError> {
    let row: Option<HeaderRow> = sqlx::query_as(
        "SELECT e.id, e.slug, e.name, e.created_by_user_id, e.model,
                e.short_description, e.description,
                e.industry_id, e.equipment_category_id, e.manufacturer_id, e.is_published,
                i.name AS industry_name, c.name AS category_name,
                m.name AS manufacturer_name, m.website AS manufacturer_website
         FROM equipment e
         INNER JOIN industry i ON i.id = e.industry_id
         INNER JOIN equipment_category c ON c.id = e.equipment_category_id
         LEFT JOIN manufacturer m ON m.id = e.manufacturer_id
         WHERE e.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let images = load_images(pool, id).await?;
    let specs = load_specs(pool, id).await?;
    let end_products = load_end_products(pool, id).await?;
    Ok(Some(row.into_detail(images, specs, end_products)))
}

#[derive(sqlx::FromRow)]
struct HeaderRow {
    id: i32,
    slug: String,
    name: String,
    created_by_user_id: Option<Uuid>,
    model: Option<String>,
    short_description: Option<String>,
    description: Option<String>,
    industry_id: i32,
    equipment_category_id: i32,
    manufacturer_id: Option<i32>,
    is_published: bool,
    industry_name: String,
    category_name: String,
    manufacturer_name: Option<String>,
    manufacturer_website: Option<String>,
}

impl HeaderRow {
    fn into_detail(
        self,
        images: Vec<EquipmentImage>,
        specs: Vec<EquipmentSpec>,
        end_products: Vec<EndProduct>,
    ) -> EquipmentDetail {
        EquipmentDetail {
            id: self.id,
            slug: self.slug,
            name: self.name,
            created_by_user_id: self.created_by_user_id.map(|u| u.to_string()),
            model: self.model,
            short_description: self.short_description,
            description: self.description,
            industry_id: self.industry_id,
            equipment_category_id: self.equipment_category_id,
            manufacturer_id: self.manufacturer_id,
            is_published: self.is_published,
            industry_name: self.industry_name,
            category_name: self.category_name,
            manufacturer_name: self.manufacturer_name,
            manufacturer_website: self.manufacturer_website,
            images,
            specs,
            end_products,
        }
    }
}

async fn load_images(
    pool: &PgPool,
    equipment_id: i32,
) -> Result<Vec<EquipmentImage>, PersistError> {
    let rows: Vec<(i32, i32, String, Option<String>, bool, i32)> = sqlx::query_as(
        "SELECT id, equipment_id, url, alt_text, is_primary, sort_order
         FROM equipment_image WHERE equipment_id = $1 ORDER BY sort_order, id",
    )
    .bind(equipment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, equipment_id, url, alt_text, is_primary, sort_order)| EquipmentImage {
                id,
                equipment_id,
                url,
                alt_text,
                is_primary,
                sort_order,
            },
        )
        .collect())
}

async fn load_specs(pool: &PgPool, equipment_id: i32) -> Result<Vec<EquipmentSpec>, PersistError> {
    let rows: Vec<(i32, i32, String, String, Option<String>, i32)> = sqlx::query_as(
        "SELECT id, equipment_id, spec_key, spec_value, unit, sort_order
         FROM equipment_spec WHERE equipment_id = $1 ORDER BY sort_order, id",
    )
    .bind(equipment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, equipment_id, spec_key, spec_value, unit, sort_order)| EquipmentSpec {
                id,
                equipment_id,
                spec_key,
                spec_value,
                unit,
                sort_order,
            },
        )
        .collect())
}

async fn load_end_products(
    pool: &PgPool,
    equipment_id: i32,
) -> Result<Vec<EndProduct>, PersistError> {
    let rows: Vec<(i32, String, String, i32)> = sqlx::query_as(
        "SELECT ep.id, ep.name, ep.slug, ep.sort_order
         FROM end_product ep
         INNER JOIN equipment_end_product eep ON eep.end_product_id = ep.id
         WHERE eep.equipment_id = $1
         ORDER BY ep.sort_order, ep.name",
    )
    .bind(equipment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, slug, sort_order)| EndProduct {
            id,
            name,
            slug,
            sort_order,
        })
        .collect())
}

fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in name.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        "equipment".to_owned()
    } else {
        trimmed
    }
}

async fn unique_slug(pool: &PgPool, base: &str) -> Result<String, PersistError> {
    unique_slug_excluding(pool, base, 0).await
}

async fn unique_slug_excluding(
    pool: &PgPool,
    base: &str,
    exclude_id: i32,
) -> Result<String, PersistError> {
    for n in 0..1000 {
        let candidate = if n == 0 {
            base.to_owned()
        } else {
            format!("{base}-{n}")
        };
        let exists: Option<(i32,)> =
            sqlx::query_as("SELECT id FROM equipment WHERE slug = $1 AND id <> $2")
                .bind(&candidate)
                .bind(exclude_id)
                .fetch_optional(pool)
                .await?;
        if exists.is_none() {
            return Ok(candidate);
        }
    }
    Err(PersistError::Invalid("could not allocate slug".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("Planetary Mixer PM-200"), "planetary-mixer-pm-200");
        assert_eq!(slugify("!!!"), "equipment");
    }
}

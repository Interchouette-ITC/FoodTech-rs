//! Catalog persistence: equipment list/detail, lookups, contact requests.

use foodtech_domain::{EndProduct, EquipmentCategory, EquipmentImage, EquipmentSpec, Industry};
use serde::Serialize;
use sqlx::PgPool;

use crate::PersistError;

/// Default list page size.
pub const DEFAULT_PAGE_SIZE: i64 = 12;
/// Max list page size.
pub const MAX_PAGE_SIZE: i64 = 50;

/// Sort options for equipment list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EquipmentSort {
    /// Alphabetical by name.
    #[default]
    Name,
    /// Newest `created_at` first.
    Newest,
}

/// Filters for published equipment list.
#[derive(Debug, Clone, Default)]
pub struct EquipmentListFilter {
    /// Industry id.
    pub industry_id: Option<i32>,
    /// Category id.
    pub equipment_category_id: Option<i32>,
    /// Manufacturer id.
    pub manufacturer_id: Option<i32>,
    /// Name search (`ILIKE`).
    pub q: Option<String>,
    /// 1-based page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Sort mode.
    pub sort: EquipmentSort,
}

impl EquipmentListFilter {
    /// Clamps `page` / `page_size` to safe bounds.
    #[must_use]
    pub const fn normalized(mut self) -> Self {
        if self.page < 1 {
            self.page = 1;
        }
        if self.page_size < 1 {
            self.page_size = DEFAULT_PAGE_SIZE;
        }
        if self.page_size > MAX_PAGE_SIZE {
            self.page_size = MAX_PAGE_SIZE;
        }
        self
    }

    /// SQL `OFFSET`.
    #[must_use]
    pub const fn offset(&self) -> i64 {
        (self.page - 1) * self.page_size
    }
}

/// Card row for equipment list.
#[derive(Debug, Clone)]
pub struct EquipmentListItem {
    /// Equipment id.
    pub id: i32,
    /// Slug.
    pub slug: String,
    /// Name.
    pub name: String,
    /// Model.
    pub model: Option<String>,
    /// Short description.
    pub short_description: Option<String>,
    /// Industry id.
    pub industry_id: i32,
    /// Category id.
    pub equipment_category_id: i32,
    /// Manufacturer id.
    pub manufacturer_id: Option<i32>,
    /// Industry display name.
    pub industry_name: String,
    /// Category display name.
    pub category_name: String,
    /// Manufacturer display name.
    pub manufacturer_name: Option<String>,
    /// Primary image URL.
    pub image_url: String,
}

/// Paginated list result.
#[derive(Debug, Clone)]
pub struct EquipmentListPage {
    /// Items on this page.
    pub items: Vec<EquipmentListItem>,
    /// Current page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total matching rows.
    pub total_items: i64,
}

impl EquipmentListPage {
    /// Total pages (at least 1 when empty).
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

/// Full published equipment detail.
#[derive(Debug, Clone, Serialize)]
pub struct EquipmentDetail {
    /// Equipment id.
    pub id: i32,
    /// Slug.
    pub slug: String,
    /// Name.
    pub name: String,
    /// Creating user id (UUID string).
    pub created_by_user_id: Option<String>,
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
    /// Industry name.
    pub industry_name: String,
    /// Category name.
    pub category_name: String,
    /// Manufacturer name.
    pub manufacturer_name: Option<String>,
    /// Manufacturer website.
    pub manufacturer_website: Option<String>,
    /// Images.
    pub images: Vec<EquipmentImage>,
    /// Specs.
    pub specs: Vec<EquipmentSpec>,
    /// End products.
    pub end_products: Vec<EndProduct>,
}

/// Public manufacturer lookup row.
#[derive(Debug, Clone)]
pub struct ManufacturerLookup {
    /// Id.
    pub id: i32,
    /// Name.
    pub name: String,
}

/// All public lookups in one payload.
#[derive(Debug, Clone)]
pub struct Lookups {
    /// Industries.
    pub industries: Vec<Industry>,
    /// Categories.
    pub equipment_categories: Vec<EquipmentCategory>,
    /// Manufacturers.
    pub manufacturers: Vec<ManufacturerLookup>,
    /// End products.
    pub end_products: Vec<EndProduct>,
}

/// Input for creating a contact request.
#[derive(Debug, Clone)]
pub struct NewContactRequest {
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

/// Lists published equipment with filters and pagination.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_equipment(
    pool: &PgPool,
    filter: EquipmentListFilter,
) -> Result<EquipmentListPage, PersistError> {
    let filter = filter.normalized();
    let total_items = count_equipment(pool, &filter).await?;
    let items = fetch_equipment_page(pool, &filter).await?;
    Ok(EquipmentListPage {
        items,
        page: filter.page,
        page_size: filter.page_size,
        total_items,
    })
}

async fn count_equipment(pool: &PgPool, filter: &EquipmentListFilter) -> Result<i64, PersistError> {
    let total_items: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM equipment e
         WHERE e.is_published = TRUE
           AND ($1::int IS NULL OR e.industry_id = $1)
           AND ($2::int IS NULL OR e.equipment_category_id = $2)
           AND ($3::int IS NULL OR e.manufacturer_id = $3)
           AND ($4::text IS NULL OR e.name ILIKE '%' || $4 || '%')",
    )
    .bind(filter.industry_id)
    .bind(filter.equipment_category_id)
    .bind(filter.manufacturer_id)
    .bind(filter.q.as_deref())
    .fetch_one(pool)
    .await?;
    Ok(total_items.0)
}

#[derive(sqlx::FromRow)]
struct EquipmentListRow {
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

async fn fetch_equipment_page(
    pool: &PgPool,
    filter: &EquipmentListFilter,
) -> Result<Vec<EquipmentListItem>, PersistError> {
    let order_newest = matches!(filter.sort, EquipmentSort::Newest);
    let rows: Vec<EquipmentListRow> = sqlx::query_as(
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
         WHERE e.is_published = TRUE
           AND ($1::int IS NULL OR e.industry_id = $1)
           AND ($2::int IS NULL OR e.equipment_category_id = $2)
           AND ($3::int IS NULL OR e.manufacturer_id = $3)
           AND ($4::text IS NULL OR e.name ILIKE '%' || $4 || '%')
         ORDER BY
           CASE WHEN $5 THEN e.created_at END DESC NULLS LAST,
           e.name ASC
         LIMIT $6 OFFSET $7",
    )
    .bind(filter.industry_id)
    .bind(filter.equipment_category_id)
    .bind(filter.manufacturer_id)
    .bind(filter.q.as_deref())
    .bind(order_newest)
    .bind(filter.page_size)
    .bind(filter.offset())
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(EquipmentListItem::from).collect())
}

impl From<EquipmentListRow> for EquipmentListItem {
    fn from(row: EquipmentListRow) -> Self {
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

/// Loads a published equipment by numeric id or slug.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_equipment_by_key(
    pool: &PgPool,
    key: &str,
) -> Result<Option<EquipmentDetail>, PersistError> {
    let Some(row) = fetch_equipment_header(pool, key).await? else {
        return Ok(None);
    };
    let images = load_images(pool, row.id).await?;
    let specs = load_specs(pool, row.id).await?;
    let end_products = load_end_products(pool, row.id).await?;
    Ok(Some(row.into_detail(images, specs, end_products)))
}

#[derive(sqlx::FromRow)]
struct EquipmentHeaderRow {
    id: i32,
    slug: String,
    name: String,
    created_by_user_id: Option<uuid::Uuid>,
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

impl EquipmentHeaderRow {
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

async fn fetch_equipment_header(
    pool: &PgPool,
    key: &str,
) -> Result<Option<EquipmentHeaderRow>, PersistError> {
    if let Ok(id) = key.parse::<i32>() {
        return Ok(sqlx::query_as(
            "SELECT e.id, e.slug, e.name, e.created_by_user_id, e.model,
                    e.short_description, e.description,
                    e.industry_id, e.equipment_category_id, e.manufacturer_id, e.is_published,
                    i.name AS industry_name, c.name AS category_name,
                    m.name AS manufacturer_name, m.website AS manufacturer_website
             FROM equipment e
             INNER JOIN industry i ON i.id = e.industry_id
             INNER JOIN equipment_category c ON c.id = e.equipment_category_id
             LEFT JOIN manufacturer m ON m.id = e.manufacturer_id
             WHERE e.id = $1 AND e.is_published = TRUE",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?);
    }
    Ok(sqlx::query_as(
        "SELECT e.id, e.slug, e.name, e.created_by_user_id, e.model,
                e.short_description, e.description,
                e.industry_id, e.equipment_category_id, e.manufacturer_id, e.is_published,
                i.name AS industry_name, c.name AS category_name,
                m.name AS manufacturer_name, m.website AS manufacturer_website
         FROM equipment e
         INNER JOIN industry i ON i.id = e.industry_id
         INNER JOIN equipment_category c ON c.id = e.equipment_category_id
         LEFT JOIN manufacturer m ON m.id = e.manufacturer_id
         WHERE e.slug = $1 AND e.is_published = TRUE",
    )
    .bind(key)
    .fetch_optional(pool)
    .await?)
}

/// Loads all public lookup tables.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn load_lookups(pool: &PgPool) -> Result<Lookups, PersistError> {
    let industries: Vec<(i32, String, String, i32)> =
        sqlx::query_as("SELECT id, name, slug, sort_order FROM industry ORDER BY sort_order, name")
            .fetch_all(pool)
            .await?;

    let categories: Vec<(i32, Option<i32>, String, String, i32)> = sqlx::query_as(
        "SELECT id, parent_id, name, slug, sort_order
         FROM equipment_category
         ORDER BY sort_order, name",
    )
    .fetch_all(pool)
    .await?;

    let manufacturers: Vec<(i32, String)> =
        sqlx::query_as("SELECT id, name FROM manufacturer ORDER BY name")
            .fetch_all(pool)
            .await?;

    let end_products: Vec<(i32, String, String, i32)> = sqlx::query_as(
        "SELECT id, name, slug, sort_order FROM end_product ORDER BY sort_order, name",
    )
    .fetch_all(pool)
    .await?;

    Ok(Lookups {
        industries: industries
            .into_iter()
            .map(|(id, name, slug, sort_order)| Industry {
                id,
                name,
                slug,
                sort_order,
            })
            .collect(),
        equipment_categories: categories
            .into_iter()
            .map(
                |(id, parent_id, name, slug, sort_order)| EquipmentCategory {
                    id,
                    parent_id,
                    name,
                    slug,
                    sort_order,
                },
            )
            .collect(),
        manufacturers: manufacturers
            .into_iter()
            .map(|(id, name)| ManufacturerLookup { id, name })
            .collect(),
        end_products: end_products
            .into_iter()
            .map(|(id, name, slug, sort_order)| EndProduct {
                id,
                name,
                slug,
                sort_order,
            })
            .collect(),
    })
}

/// Inserts a contact request. When `equipment_id` is set, verifies published listing.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] or [`PersistError::NotFound`] when equipment is missing.
pub async fn insert_contact_request(
    pool: &PgPool,
    input: &NewContactRequest,
) -> Result<i64, PersistError> {
    let (equipment_id, equipment_name) = if let Some(id) = input.equipment_id {
        let row: Option<(i32, String)> =
            sqlx::query_as("SELECT id, name FROM equipment WHERE id = $1 AND is_published = TRUE")
                .bind(id)
                .fetch_optional(pool)
                .await?;
        let Some((id, name)) = row else {
            return Err(PersistError::NotFound("equipment not found".to_owned()));
        };
        (Some(id), Some(name))
    } else {
        (None, Some("General inquiry".to_owned()))
    };

    let row: (i64,) = sqlx::query_as(
        "INSERT INTO contact_request
            (equipment_id, equipment_name, name, email, phone, company, message, source_url, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'New')
         RETURNING id",
    )
    .bind(equipment_id)
    .bind(equipment_name)
    .bind(&input.name)
    .bind(&input.email)
    .bind(&input.phone)
    .bind(&input.company)
    .bind(&input.message)
    .bind(&input.source_url)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

async fn load_images(
    pool: &PgPool,
    equipment_id: i32,
) -> Result<Vec<EquipmentImage>, PersistError> {
    let rows: Vec<(i32, i32, String, Option<String>, bool, i32)> = sqlx::query_as(
        "SELECT id, equipment_id, url, alt_text, is_primary, sort_order
         FROM equipment_image
         WHERE equipment_id = $1
         ORDER BY sort_order, id",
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
         FROM equipment_spec
         WHERE equipment_id = $1
         ORDER BY sort_order, id",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_normalized_clamps() {
        let filter = EquipmentListFilter {
            page: 0,
            page_size: 999,
            ..EquipmentListFilter::default()
        }
        .normalized();
        assert_eq!(filter.page, 1);
        assert_eq!(filter.page_size, MAX_PAGE_SIZE);
    }

    #[test]
    fn total_pages_math() {
        let page = EquipmentListPage {
            items: vec![],
            page: 1,
            page_size: 12,
            total_items: 25,
        };
        assert_eq!(page.total_pages(), 3);
    }
}

//! Admin persistence: lookups CRUD, users, contact requests.

use foodtech_domain::{EquipmentCategory, Industry, Manufacturer};
use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::catalog::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};

/// Industry create/update fields.
#[derive(Debug, Clone)]
pub struct IndustryWrite {
    /// Name.
    pub name: String,
    /// Slug.
    pub slug: String,
    /// Sort order.
    pub sort_order: i32,
}

/// Category create/update fields.
#[derive(Debug, Clone)]
pub struct CategoryWrite {
    /// Name.
    pub name: String,
    /// Slug.
    pub slug: String,
    /// Optional parent.
    pub parent_id: Option<i32>,
    /// Sort order.
    pub sort_order: i32,
}

/// Manufacturer create/update fields.
#[derive(Debug, Clone)]
pub struct ManufacturerWrite {
    /// Name.
    pub name: String,
    /// Country.
    pub country: Option<String>,
    /// Website.
    pub website: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Address.
    pub address: Option<String>,
    /// Contact person.
    pub contact_person: Option<String>,
    /// Contact phone.
    pub contact_phone: Option<String>,
    /// Contact email.
    pub contact_email: Option<String>,
}

/// Admin user list row (no password).
#[derive(Debug, Clone, serde::Serialize)]
pub struct AdminUser {
    /// User id.
    pub id: Uuid,
    /// Email.
    pub email: String,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Company.
    pub company: String,
    /// Roles.
    pub roles: Vec<String>,
    /// Linked manufacturer.
    pub manufacturer_id: Option<i32>,
}

/// Paginated users.
#[derive(Debug, Clone)]
pub struct AdminUserPage {
    /// Items.
    pub items: Vec<AdminUser>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total.
    pub total_items: i64,
}

impl AdminUserPage {
    /// Total pages.
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

/// Contact request admin row.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AdminContactRequest {
    /// Id.
    pub id: i64,
    /// Equipment id.
    pub equipment_id: Option<i32>,
    /// Equipment name snapshot.
    pub equipment_name: Option<String>,
    /// Name.
    pub name: String,
    /// Email.
    pub email: Option<String>,
    /// Phone.
    pub phone: Option<String>,
    /// Company.
    pub company: Option<String>,
    /// Message.
    pub message: Option<String>,
    /// Source URL.
    pub source_url: Option<String>,
    /// Status.
    pub status: String,
    /// Created at (RFC3339).
    pub created_at: String,
}

/// Contact list page.
#[derive(Debug, Clone)]
pub struct AdminContactPage {
    /// Items.
    pub items: Vec<AdminContactRequest>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total.
    pub total_items: i64,
}

impl AdminContactPage {
    /// Total pages.
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

fn clamp_page(page: i64, page_size: i64) -> (i64, i64) {
    let page = if page < 1 { 1 } else { page };
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let page_size = if page_size < 1 {
        DEFAULT_PAGE_SIZE
    } else {
        page_size
    };
    (page, page_size)
}

/// Lists industries ordered by sort then name.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_industries(pool: &PgPool) -> Result<Vec<Industry>, PersistError> {
    let rows: Vec<(i32, String, String, i32)> =
        sqlx::query_as("SELECT id, name, slug, sort_order FROM industry ORDER BY sort_order, name")
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, slug, sort_order)| Industry {
            id,
            name,
            slug,
            sort_order,
        })
        .collect())
}

/// Gets one industry.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_industry(pool: &PgPool, id: i32) -> Result<Option<Industry>, PersistError> {
    let row: Option<(i32, String, String, i32)> =
        sqlx::query_as("SELECT id, name, slug, sort_order FROM industry WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(id, name, slug, sort_order)| Industry {
        id,
        name,
        slug,
        sort_order,
    }))
}

/// Creates an industry.
///
/// # Errors
///
/// Returns [`PersistError`] on unique conflict or SQL failure.
pub async fn create_industry(pool: &PgPool, write: &IndustryWrite) -> Result<i32, PersistError> {
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO industry (name, slug, sort_order) VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(&write.name)
    .bind(&write.slug)
    .bind(write.sort_order)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates an industry.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] or unique conflict.
pub async fn update_industry(
    pool: &PgPool,
    id: i32,
    write: &IndustryWrite,
) -> Result<(), PersistError> {
    let result = sqlx::query("UPDATE industry SET name=$1, slug=$2, sort_order=$3 WHERE id=$4")
        .bind(&write.name)
        .bind(&write.slug)
        .bind(write.sort_order)
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("industry not found".to_owned()));
    }
    Ok(())
}

/// Deletes an industry.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_industry(pool: &PgPool, id: i32) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM industry WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("industry not found".to_owned()));
    }
    Ok(())
}

/// Lists categories, optionally filtered by parent.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_categories(
    pool: &PgPool,
    parent_id: Option<i32>,
) -> Result<Vec<EquipmentCategory>, PersistError> {
    let rows: Vec<(i32, Option<i32>, String, String, i32)> = if let Some(parent) = parent_id {
        sqlx::query_as(
            "SELECT id, parent_id, name, slug, sort_order FROM equipment_category
             WHERE parent_id = $1 ORDER BY sort_order, name",
        )
        .bind(parent)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, parent_id, name, slug, sort_order FROM equipment_category
             ORDER BY sort_order, name",
        )
        .fetch_all(pool)
        .await?
    };
    Ok(rows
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
        .collect())
}

/// Gets one category.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_category(
    pool: &PgPool,
    id: i32,
) -> Result<Option<EquipmentCategory>, PersistError> {
    let row: Option<(i32, Option<i32>, String, String, i32)> = sqlx::query_as(
        "SELECT id, parent_id, name, slug, sort_order FROM equipment_category WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(
        |(id, parent_id, name, slug, sort_order)| EquipmentCategory {
            id,
            parent_id,
            name,
            slug,
            sort_order,
        },
    ))
}

/// Creates a category.
///
/// # Errors
///
/// Returns [`PersistError`] on SQL failure.
pub async fn create_category(pool: &PgPool, write: &CategoryWrite) -> Result<i32, PersistError> {
    if let Some(parent) = write.parent_id {
        let exists: Option<(i32,)> =
            sqlx::query_as("SELECT id FROM equipment_category WHERE id = $1")
                .bind(parent)
                .fetch_optional(pool)
                .await?;
        if exists.is_none() {
            return Err(PersistError::Invalid(
                "parent category not found".to_owned(),
            ));
        }
    }
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO equipment_category (parent_id, name, slug, sort_order)
         VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(write.parent_id)
    .bind(&write.name)
    .bind(&write.slug)
    .bind(write.sort_order)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a category.
///
/// # Errors
///
/// Returns [`PersistError`] on missing or conflict.
pub async fn update_category(
    pool: &PgPool,
    id: i32,
    write: &CategoryWrite,
) -> Result<(), PersistError> {
    if write.parent_id == Some(id) {
        return Err(PersistError::Invalid(
            "category cannot be its own parent".to_owned(),
        ));
    }
    let result = sqlx::query(
        "UPDATE equipment_category SET parent_id=$1, name=$2, slug=$3, sort_order=$4 WHERE id=$5",
    )
    .bind(write.parent_id)
    .bind(&write.name)
    .bind(&write.slug)
    .bind(write.sort_order)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("category not found".to_owned()));
    }
    Ok(())
}

/// Deletes a category when it has no children.
///
/// # Errors
///
/// Returns [`PersistError::Invalid`] when children exist.
pub async fn delete_category(pool: &PgPool, id: i32) -> Result<(), PersistError> {
    let children: (i64,) =
        sqlx::query_as("SELECT COUNT(*)::bigint FROM equipment_category WHERE parent_id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?;
    if children.0 > 0 {
        return Err(PersistError::Invalid(
            "category has child categories".to_owned(),
        ));
    }
    let result = sqlx::query("DELETE FROM equipment_category WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("category not found".to_owned()));
    }
    Ok(())
}

/// Lists manufacturers.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_manufacturers(pool: &PgPool) -> Result<Vec<Manufacturer>, PersistError> {
    let rows: Vec<ManufacturerRow> = sqlx::query_as(
        "SELECT id, name, country, website, notes, address, contact_person, contact_phone, contact_email
         FROM manufacturer ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Manufacturer::from).collect())
}

/// Gets one manufacturer.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_manufacturer(
    pool: &PgPool,
    id: i32,
) -> Result<Option<Manufacturer>, PersistError> {
    let row: Option<ManufacturerRow> = sqlx::query_as(
        "SELECT id, name, country, website, notes, address, contact_person, contact_phone, contact_email
         FROM manufacturer WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Manufacturer::from))
}

#[derive(sqlx::FromRow)]
struct ManufacturerRow {
    id: i32,
    name: String,
    country: Option<String>,
    website: Option<String>,
    notes: Option<String>,
    address: Option<String>,
    contact_person: Option<String>,
    contact_phone: Option<String>,
    contact_email: Option<String>,
}

impl From<ManufacturerRow> for Manufacturer {
    fn from(row: ManufacturerRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            country: row.country,
            website: row.website,
            notes: row.notes,
            address: row.address,
            contact_person: row.contact_person,
            contact_phone: row.contact_phone,
            contact_email: row.contact_email,
        }
    }
}

/// Creates a manufacturer.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on insert failure.
pub async fn create_manufacturer(
    pool: &PgPool,
    write: &ManufacturerWrite,
) -> Result<i32, PersistError> {
    let row: (i32,) = sqlx::query_as(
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
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Updates a manufacturer.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_manufacturer(
    pool: &PgPool,
    id: i32,
    write: &ManufacturerWrite,
) -> Result<(), PersistError> {
    let result = sqlx::query(
        "UPDATE manufacturer SET
            name=$1, country=$2, website=$3, notes=$4, address=$5,
            contact_person=$6, contact_phone=$7, contact_email=$8, updated_at=NOW()
         WHERE id=$9",
    )
    .bind(&write.name)
    .bind(&write.country)
    .bind(&write.website)
    .bind(&write.notes)
    .bind(&write.address)
    .bind(&write.contact_person)
    .bind(&write.contact_phone)
    .bind(&write.contact_email)
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("manufacturer not found".to_owned()));
    }
    Ok(())
}

/// Deletes a manufacturer.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_manufacturer(pool: &PgPool, id: i32) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM manufacturer WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("manufacturer not found".to_owned()));
    }
    Ok(())
}

/// Lists users with roles.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_users(
    pool: &PgPool,
    page: i64,
    page_size: i64,
) -> Result<AdminUserPage, PersistError> {
    let (page, page_size) = clamp_page(page, page_size);
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*)::bigint FROM app_user")
        .fetch_one(pool)
        .await?;
    let rows: Vec<(Uuid, String, String, String, String, Option<i32>)> = sqlx::query_as(
        "SELECT id, email, first_name, last_name, company, manufacturer_id
         FROM app_user ORDER BY email LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind((page - 1) * page_size)
    .fetch_all(pool)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for (id, email, first_name, last_name, company, manufacturer_id) in rows {
        let roles = load_user_roles(pool, id).await?;
        items.push(AdminUser {
            id,
            email,
            first_name,
            last_name,
            company,
            roles,
            manufacturer_id,
        });
    }
    Ok(AdminUserPage {
        items,
        page,
        page_size,
        total_items: total.0,
    })
}

/// Gets one user.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_user(pool: &PgPool, id: Uuid) -> Result<Option<AdminUser>, PersistError> {
    let row: Option<(Uuid, String, String, String, String, Option<i32>)> = sqlx::query_as(
        "SELECT id, email, first_name, last_name, company, manufacturer_id FROM app_user WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((id, email, first_name, last_name, company, manufacturer_id)) = row else {
        return Ok(None);
    };
    let roles = load_user_roles(pool, id).await?;
    Ok(Some(AdminUser {
        id,
        email,
        first_name,
        last_name,
        company,
        roles,
        manufacturer_id,
    }))
}

/// Replaces user roles by name.
///
/// # Errors
///
/// Returns [`PersistError::Invalid`] when a role name is unknown.
pub async fn replace_user_roles(
    pool: &PgPool,
    user_id: Uuid,
    role_names: &[String],
) -> Result<(), PersistError> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(PersistError::NotFound("user not found".to_owned()));
    }
    let mut role_ids = Vec::with_capacity(role_names.len());
    for name in role_names {
        let row: Option<(i32,)> = sqlx::query_as("SELECT id FROM role WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
        let Some((id,)) = row else {
            return Err(PersistError::Invalid(format!("unknown role `{name}`")));
        };
        role_ids.push(id);
    }
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM user_role WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for role_id in role_ids {
        sqlx::query(
            "INSERT INTO user_role (user_id, role_id) VALUES ($1,$2) ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Sets or clears user manufacturer link.
///
/// # Errors
///
/// Returns [`PersistError`] when user or manufacturer is missing.
pub async fn set_user_manufacturer(
    pool: &PgPool,
    user_id: Uuid,
    manufacturer_id: Option<i32>,
) -> Result<(), PersistError> {
    if let Some(mfr) = manufacturer_id {
        let exists: Option<(i32,)> = sqlx::query_as("SELECT id FROM manufacturer WHERE id = $1")
            .bind(mfr)
            .fetch_optional(pool)
            .await?;
        if exists.is_none() {
            return Err(PersistError::Invalid("manufacturer not found".to_owned()));
        }
    }
    let result = sqlx::query("UPDATE app_user SET manufacturer_id = $1 WHERE id = $2")
        .bind(manufacturer_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("user not found".to_owned()));
    }
    Ok(())
}

/// Lists contact requests newest first.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_contact_requests(
    pool: &PgPool,
    page: i64,
    page_size: i64,
    status: Option<&str>,
) -> Result<AdminContactPage, PersistError> {
    let (page, page_size) = clamp_page(page, page_size);
    let total: (i64,) = if let Some(status) = status {
        sqlx::query_as("SELECT COUNT(*)::bigint FROM contact_request WHERE status = $1")
            .bind(status)
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_as("SELECT COUNT(*)::bigint FROM contact_request")
            .fetch_one(pool)
            .await?
    };
    let rows: Vec<ContactRow> = if let Some(status) = status {
        sqlx::query_as(
            "SELECT id, equipment_id, equipment_name, name, email, phone, company, message,
                    source_url, status, created_at
             FROM contact_request WHERE status = $1
             ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(status)
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, equipment_id, equipment_name, name, email, phone, company, message,
                    source_url, status, created_at
             FROM contact_request
             ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(pool)
        .await?
    };
    Ok(AdminContactPage {
        items: rows.into_iter().map(AdminContactRequest::from).collect(),
        page,
        page_size,
        total_items: total.0,
    })
}

/// Gets one contact request.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_contact_request(
    pool: &PgPool,
    id: i64,
) -> Result<Option<AdminContactRequest>, PersistError> {
    let row: Option<ContactRow> = sqlx::query_as(
        "SELECT id, equipment_id, equipment_name, name, email, phone, company, message,
                source_url, status, created_at
         FROM contact_request WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(AdminContactRequest::from))
}

/// Updates contact request status.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_contact_status(
    pool: &PgPool,
    id: i64,
    status: &str,
) -> Result<(), PersistError> {
    let result = sqlx::query("UPDATE contact_request SET status = $1 WHERE id = $2")
        .bind(status)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound(
            "contact request not found".to_owned(),
        ));
    }
    Ok(())
}

#[derive(sqlx::FromRow)]
struct ContactRow {
    id: i64,
    equipment_id: Option<i32>,
    equipment_name: Option<String>,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    company: Option<String>,
    message: Option<String>,
    source_url: Option<String>,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<ContactRow> for AdminContactRequest {
    fn from(row: ContactRow) -> Self {
        Self {
            id: row.id,
            equipment_id: row.equipment_id,
            equipment_name: row.equipment_name,
            name: row.name,
            email: row.email,
            phone: row.phone,
            company: row.company,
            message: row.message,
            source_url: row.source_url,
            status: row.status,
            created_at: row.created_at.to_rfc3339(),
        }
    }
}

async fn load_user_roles(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>, PersistError> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT r.name FROM role r
         INNER JOIN user_role ur ON ur.role_id = r.id
         WHERE ur.user_id = $1 ORDER BY r.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(n,)| n).collect())
}

fn map_unique(error: sqlx::Error) -> PersistError {
    if matches!(
        &error,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    ) {
        PersistError::Invalid("unique constraint violated".to_owned())
    } else {
        PersistError::Sqlx(error)
    }
}

/// Builds a URL slug from a display name.
#[must_use]
pub fn slugify(name: &str) -> String {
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
        "item".to_owned()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_industry() {
        assert_eq!(slugify("Food & Bev"), "food-bev");
    }
}

//! Contact requests visible to the authenticated owner (`/v1/me/contact-requests`).

use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::admin::update_contact_status;
use crate::catalog::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
use crate::me_manufacturer::user_manufacturer_id;

/// Contact request row for the listing owner / manufacturer.
#[derive(Debug, Clone, serde::Serialize)]
pub struct MyContactRequest {
    /// Id.
    pub id: i64,
    /// Equipment id.
    pub equipment_id: Option<i32>,
    /// Equipment name snapshot.
    pub equipment_name: Option<String>,
    /// Contact name.
    pub name: String,
    /// Email.
    pub email: Option<String>,
    /// Phone.
    pub phone: Option<String>,
    /// Company.
    pub company: Option<String>,
    /// Message.
    pub message: Option<String>,
    /// Status.
    pub status: String,
    /// Created at (RFC3339).
    pub created_at: String,
    /// True when the user created the equipment.
    pub is_my_equipment: bool,
    /// True when the equipment belongs to the user's manufacturer.
    pub is_my_manufacturer: bool,
}

/// Paginated my-contact list.
#[derive(Debug, Clone)]
pub struct MyContactPage {
    /// Items.
    pub items: Vec<MyContactRequest>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total.
    pub total_items: i64,
}

impl MyContactPage {
    /// Total pages.
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

/// Lists contact requests for equipment the user owns or their manufacturer.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_my_contact_requests(
    pool: &PgPool,
    user_id: Uuid,
    page: i64,
    page_size: i64,
) -> Result<MyContactPage, PersistError> {
    let page = if page < 1 { 1 } else { page };
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE).max(1);
    let page_size = if page_size < 1 {
        DEFAULT_PAGE_SIZE
    } else {
        page_size
    };
    let offset = (page - 1) * page_size;
    let mfr_id = user_manufacturer_id(pool, user_id).await?;

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint
         FROM contact_request cr
         LEFT JOIN equipment e ON e.id = cr.equipment_id
         WHERE e.created_by_user_id = $1
            OR ($2::int IS NOT NULL AND e.manufacturer_id = $2)",
    )
    .bind(user_id)
    .bind(mfr_id)
    .fetch_one(pool)
    .await?;

    let rows: Vec<MyContactRow> = sqlx::query_as(
        "SELECT cr.id, cr.equipment_id, cr.equipment_name, cr.name, cr.email, cr.phone, cr.company,
                cr.message, cr.status, cr.created_at,
                (e.created_by_user_id = $1) AS is_my_equipment,
                ($2::int IS NOT NULL AND e.manufacturer_id = $2) AS is_my_manufacturer
         FROM contact_request cr
         LEFT JOIN equipment e ON e.id = cr.equipment_id
         WHERE e.created_by_user_id = $1
            OR ($2::int IS NOT NULL AND e.manufacturer_id = $2)
         ORDER BY cr.created_at DESC
         LIMIT $3 OFFSET $4",
    )
    .bind(user_id)
    .bind(mfr_id)
    .bind(page_size)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let items = rows.into_iter().map(MyContactRequest::from).collect();

    Ok(MyContactPage {
        items,
        page,
        page_size,
        total_items: total.0,
    })
}

/// Updates status when the request is visible to `user_id`.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when the request is not visible.
pub async fn update_my_contact_status(
    pool: &PgPool,
    user_id: Uuid,
    id: i64,
    status: &str,
) -> Result<(), PersistError> {
    let mfr_id = user_manufacturer_id(pool, user_id).await?;
    let allowed: Option<(i64,)> = sqlx::query_as(
        "SELECT cr.id
         FROM contact_request cr
         LEFT JOIN equipment e ON e.id = cr.equipment_id
         WHERE cr.id = $1
           AND (e.created_by_user_id = $2
                OR ($3::int IS NOT NULL AND e.manufacturer_id = $3))",
    )
    .bind(id)
    .bind(user_id)
    .bind(mfr_id)
    .fetch_optional(pool)
    .await?;
    if allowed.is_none() {
        return Err(PersistError::NotFound(
            "contact request not found".to_owned(),
        ));
    }
    update_contact_status(pool, id, status).await
}

#[derive(sqlx::FromRow)]
struct MyContactRow {
    id: i64,
    equipment_id: Option<i32>,
    equipment_name: Option<String>,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    company: Option<String>,
    message: Option<String>,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
    is_my_equipment: bool,
    is_my_manufacturer: bool,
}

impl From<MyContactRow> for MyContactRequest {
    fn from(row: MyContactRow) -> Self {
        Self {
            id: row.id,
            equipment_id: row.equipment_id,
            equipment_name: row.equipment_name,
            name: row.name,
            email: row.email,
            phone: row.phone,
            company: row.company,
            message: row.message,
            status: row.status,
            created_at: row.created_at.to_rfc3339(),
            is_my_equipment: row.is_my_equipment,
            is_my_manufacturer: row.is_my_manufacturer,
        }
    }
}

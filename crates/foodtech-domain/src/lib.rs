//! Pure domain types for the equipment marketplace.
//!
//! Persistence and HTTP crates must not leak into this crate.

use serde::{Deserialize, Serialize};

/// Workspace identity marker used by smoke tests and health payloads.
#[must_use]
pub const fn product_name() -> &'static str {
    "FoodTech-rs"
}

/// Named role used for authorization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    /// Primary key.
    pub id: i32,
    /// Unique role name (`Admin`, `User`, …).
    pub name: String,
}

/// Manufacturer directory entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manufacturer {
    /// Primary key.
    pub id: i32,
    /// Display name.
    pub name: String,
    /// Optional country code or name.
    pub country: Option<String>,
    /// Optional website URL.
    pub website: Option<String>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// Postal address.
    pub address: Option<String>,
    /// Contact person name.
    pub contact_person: Option<String>,
    /// Contact phone.
    pub contact_phone: Option<String>,
    /// Contact email.
    pub contact_email: Option<String>,
}

/// Industry lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Industry {
    /// Primary key.
    pub id: i32,
    /// Display name.
    pub name: String,
    /// URL slug.
    pub slug: String,
    /// Sort order ascending.
    pub sort_order: i32,
}

/// Equipment category (optional parent).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentCategory {
    /// Primary key.
    pub id: i32,
    /// Parent category id when nested.
    pub parent_id: Option<i32>,
    /// Display name.
    pub name: String,
    /// URL slug (unique among siblings).
    pub slug: String,
    /// Sort order ascending.
    pub sort_order: i32,
}

/// End-product tag linked to equipment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndProduct {
    /// Primary key.
    pub id: i32,
    /// Display name.
    pub name: String,
    /// URL slug.
    pub slug: String,
    /// Sort order ascending.
    pub sort_order: i32,
}

/// Equipment listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Equipment {
    /// Primary key.
    pub id: i32,
    /// Display name.
    pub name: String,
    /// URL slug.
    pub slug: String,
    /// Creating user id when known.
    pub created_by_user_id: Option<String>,
    /// Manufacturer model string.
    pub model: Option<String>,
    /// Short blurb.
    pub short_description: Option<String>,
    /// Long description.
    pub description: Option<String>,
    /// Industry foreign key.
    pub industry_id: i32,
    /// Category foreign key.
    pub equipment_category_id: i32,
    /// Optional manufacturer foreign key.
    pub manufacturer_id: Option<i32>,
    /// Whether the listing is public.
    pub is_published: bool,
}

/// Image attached to an equipment listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentImage {
    /// Primary key.
    pub id: i32,
    /// Parent equipment id.
    pub equipment_id: i32,
    /// Public URL path.
    pub url: String,
    /// Optional alt text.
    pub alt_text: Option<String>,
    /// Primary image flag.
    pub is_primary: bool,
    /// Sort order ascending.
    pub sort_order: i32,
}

/// Spec row on an equipment listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentSpec {
    /// Primary key.
    pub id: i32,
    /// Parent equipment id.
    pub equipment_id: i32,
    /// Spec key label.
    pub spec_key: String,
    /// Spec value.
    pub spec_value: String,
    /// Optional unit.
    pub unit: Option<String>,
    /// Sort order ascending.
    pub sort_order: i32,
}

/// Inbound contact / lead request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactRequest {
    /// Primary key.
    pub id: i64,
    /// Related equipment when set.
    pub equipment_id: Option<i32>,
    /// Snapshot of equipment name.
    pub equipment_name: Option<String>,
    /// Contact name.
    pub name: String,
    /// Optional email.
    pub email: Option<String>,
    /// Optional phone.
    pub phone: Option<String>,
    /// Optional company.
    pub company: Option<String>,
    /// Message body.
    pub message: Option<String>,
    /// Referrer / source URL.
    pub source_url: Option<String>,
    /// Workflow status (`New`, …).
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_name_is_stable() {
        assert_eq!(product_name(), "FoodTech-rs");
    }

    #[test]
    fn industry_round_trips_json() {
        let industry = Industry {
            id: 1,
            name: "Dairy".to_owned(),
            slug: "dairy".to_owned(),
            sort_order: 10,
        };
        let json = serde_json::to_string(&industry).expect("serialize");
        let parsed: Industry = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, industry);
    }
}

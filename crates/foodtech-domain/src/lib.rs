//! Pure domain types for the equipment marketplace.
//!
//! Persistence and HTTP crates must not leak into this crate.

/// Workspace identity marker used by smoke tests and health payloads.
#[must_use]
pub const fn product_name() -> &'static str {
    "FoodTech-rs"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_name_is_stable() {
        assert_eq!(product_name(), "FoodTech-rs");
    }
}

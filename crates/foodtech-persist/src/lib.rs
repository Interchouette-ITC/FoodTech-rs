//! Persistence facade for FoodTech-rs (`SQLx` + migrations land here).

use foodtech_domain::product_name;

/// Returns a short persist-layer banner for bed smoke tests.
#[must_use]
pub fn banner() -> String {
    format!("{} persist bed", product_name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_mentions_product() {
        assert!(banner().contains("FoodTech-rs"));
    }
}

//! Application kernel for FoodTech-rs.
//!
//! Serenade `boot_kernel` and the product bundle will live here.

use foodtech_domain::product_name;
use foodtech_persist::banner;

/// Bed-era kernel status string.
#[must_use]
pub fn kernel_status() -> String {
    format!("{} | {}", product_name(), banner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_status_is_non_empty() {
        assert!(!kernel_status().is_empty());
    }
}

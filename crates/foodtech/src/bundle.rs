//! Product bundle registered on the Serenade application kernel.

use serenade_bundle::{BundleError, Extension, FRAMEWORK_BUNDLE};
use serenade_config::Config;
use serenade_di::ContainerBuilder;
use serenade_kernel::BundleInterface;

/// Canonical name for [`FoodtechBundle`].
pub const FOODTECH_BUNDLE: &str = "foodtech";

/// FoodTech-rs application bundle (depends on [`FRAMEWORK_BUNDLE`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct FoodtechBundle;

impl BundleInterface for FoodtechBundle {
    fn name(&self) -> &'static str {
        FOODTECH_BUNDLE
    }

    fn dependencies(&self) -> &'static [&'static str] {
        &[FRAMEWORK_BUNDLE]
    }
}

/// DI extension for the `foodtech` package key.
#[derive(Clone, Copy, Debug, Default)]
pub struct FoodtechExtension;

impl Extension for FoodtechExtension {
    fn alias(&self) -> &'static str {
        FOODTECH_BUNDLE
    }

    fn load(&self, config: &Config, builder: &mut ContainerBuilder) -> Result<(), BundleError> {
        config.apply_to(builder.parameters_mut());
        Ok(())
    }
}

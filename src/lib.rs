#![doc = include_str!("../README.md")]

use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

/// Package settings that applications can override during configuration.
#[derive(Clone, Debug)]
pub struct Config {
    /// Whether the package is enabled.
    pub enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Register the package's defaults with the application.
pub fn service_provider() -> impl ServiceProvider {
    Package::new("{{package_name}}").config_defaults(Config::default())
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}

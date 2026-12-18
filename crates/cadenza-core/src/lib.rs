//! Cadenza core: logic and service traits. No UI dependency, so nothing here names GPUI.

/// The product name shown to users. The only place it is spelled out.
pub const PRODUCT_NAME: &str = "Cadenza";

pub mod document;
pub mod explorer;
pub mod gate;
pub mod i18n;
pub mod io;
pub mod module;
pub mod services;
pub mod settings;
pub mod solution;
pub mod sys;

pub use gate::{AllowAll, Feature, FeatureGate};
pub use io::{FileSystem, ProcessOutput, ProcessRunner, ProcessSpec};
pub use module::{Module, Services, Slot, ViewSpec};

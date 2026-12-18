//! The open-core seam. An add-on is a `Module`: it may replace services and describe views.
//! No UI types here: a view is an opaque builder that `cadenza-ui` knows how to mount.

use std::any::Any;

use crate::gate::{AllowAll, FeatureGate};

/// Where a view appears. Public builds pass no modules, so no add-on slot is ever shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    LeftTab,
    BottomTab,
    EditorTab,
    MenuItem,
}

pub struct ViewSpec {
    pub slot: Slot,
    /// Translation key, never display text.
    pub title: &'static str,
    /// Icon name known to the UI layer.
    pub icon: &'static str,
    /// Opaque on purpose, keeping GPUI out of core: `cadenza-ui` downcasts it to its
    /// `ViewBuilder` in exactly one place and logs and skips anything else.
    pub build: Box<dyn Any>,
}

/// Services a module may replace at startup (e.g. Pro swaps the gate for a licence check).
pub struct Services {
    pub gate: Box<dyn FeatureGate>,
}

impl Default for Services {
    fn default() -> Self {
        Self {
            gate: Box::new(AllowAll),
        }
    }
}

pub trait Module {
    fn id(&self) -> &'static str;
    fn register(&self, _services: &mut Services) {}
    fn views(&self) -> Vec<ViewSpec> {
        Vec::new()
    }
}

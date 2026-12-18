//! Feature gate. Everything is allowed for now; the licence check will live only in `cadenza-pro`.

/// Named capability a module may ask about. Grows when the first gated feature exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {}

pub trait FeatureGate {
    fn allows(&self, feature: Feature) -> bool;
}

pub struct AllowAll;

impl FeatureGate for AllowAll {
    fn allows(&self, feature: Feature) -> bool {
        match feature {}
    }
}

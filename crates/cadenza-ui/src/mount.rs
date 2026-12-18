//! How the app discovers a module's views: one downcast, here, and nowhere else.

use cadenza_core::{Module, Services, Slot};
use gpui::{AnyView, App, Window};

/// What a module puts in `ViewSpec::build`: a closure that makes the view.
pub type ViewBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView>;

pub struct MountedView {
    pub slot: Slot,
    pub title: &'static str,
    pub icon: &'static str,
    pub build: ViewBuilder,
}

/// Registers every module's services and collects its views. A view whose `build` is not a
/// `ViewBuilder` is logged and skipped: a bad add-on must not take the IDE down.
pub fn mount_modules(modules: &[Box<dyn Module>], services: &mut Services) -> Vec<MountedView> {
    let mut mounted = Vec::new();
    for module in modules {
        module.register(services);
        for spec in module.views() {
            match spec.build.downcast::<ViewBuilder>() {
                Ok(build) => mounted.push(MountedView {
                    slot: spec.slot,
                    title: spec.title,
                    icon: spec.icon,
                    build: *build,
                }),
                Err(_) => eprintln!(
                    "cadenza: module '{}' view '{}' is not a ViewBuilder; skipped",
                    module.id(),
                    spec.title
                ),
            }
        }
    }
    mounted
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadenza_core::ViewSpec;

    struct Fake;
    impl Module for Fake {
        fn id(&self) -> &'static str {
            "fake"
        }
        fn views(&self) -> Vec<ViewSpec> {
            let good: ViewBuilder = Box::new(|_, _| unreachable!("not built in this test"));
            vec![
                ViewSpec {
                    slot: Slot::LeftTab,
                    title: "fake.good",
                    icon: "x",
                    build: Box::new(good),
                },
                ViewSpec {
                    slot: Slot::BottomTab,
                    title: "fake.bad",
                    icon: "x",
                    build: Box::new(42u8),
                },
            ]
        }
    }

    #[test]
    fn mounts_good_views_and_skips_bad_ones() {
        let mut services = Services::default();
        let mounted = mount_modules(&[Box::new(Fake)], &mut services);
        assert_eq!(mounted.len(), 1);
        assert_eq!(mounted[0].title, "fake.good");
    }

    #[test]
    fn no_modules_mounts_nothing() {
        assert!(mount_modules(&[], &mut Services::default()).is_empty());
    }
}

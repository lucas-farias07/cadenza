//! Cadenza GPUI views.

mod assets;
#[doc(hidden)]
pub mod fontcheck;
mod fonts;
mod mount;
mod shell;
#[doc(hidden)]
pub mod spike;
pub mod theme;

pub use mount::{MountedView, ViewBuilder, mount_modules};

use cadenza_core::{Module, PRODUCT_NAME, Services};
use gpui::{
    App, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

/// Starts the IDE. The public binary passes no modules.
pub fn run(modules: Vec<Box<dyn Module>>) {
    let mut services = Services::default();
    let _mounted = mount_modules(&modules, &mut services);
    application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some(PRODUCT_NAME.into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| shell::Shell::new()),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

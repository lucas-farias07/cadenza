//! Cadenza GPUI views.

mod mount;
pub mod theme;

pub use mount::{MountedView, ViewBuilder, mount_modules};

use cadenza_core::{Module, PRODUCT_NAME, Services};
use gpui::{
    App, Bounds, Context, TaskExt, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Shell;

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(PRODUCT_NAME)
    }
}

/// Starts the IDE. The public binary passes no modules.
pub fn run(modules: Vec<Box<dyn Module>>) {
    let mut services = Services::default();
    let _mounted = mount_modules(&modules, &mut services);
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Shell),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

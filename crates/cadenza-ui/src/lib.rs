//! Cadenza GPUI views.

mod assets;
#[doc(hidden)]
pub mod fontcheck;
mod fonts;
mod gpu;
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
    let started = std::time::Instant::now();
    let debug = std::env::args().any(|a| a == "--debug");
    gpu::install_startup_panic_hook();
    let software = match gpu::check(std::env::args().any(|a| a == gpu::SOFTWARE_FLAG)) {
        gpu::Check::Run { software } => software,
        gpu::Check::Stop(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };
    let mut services = Services::default();
    let _mounted = mount_modules(&modules, &mut services);
    application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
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
                move |window, cx| {
                    gpu::window_is_up();
                    match window.gpu_specs() {
                        Some(g) => eprintln!(
                            "cadenza: adapter in use: {} ({})",
                            g.device_name, g.driver_name
                        ),
                        None => eprintln!("cadenza: adapter in use: unknown"),
                    }
                    cx.new(|_| shell::Shell::new(software, debug.then_some(started)))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

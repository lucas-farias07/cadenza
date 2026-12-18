//! Cadenza GPUI views.

mod actions;
mod assets;
#[doc(hidden)]
pub mod fontcheck;
mod fonts;
mod gpu;
mod menu;
mod mount;
mod settings_page;
mod shell;
#[doc(hidden)]
pub mod spike;
mod tabs;
pub mod theme;

pub use mount::{MountedView, ViewBuilder, mount_modules};

use cadenza_core::services::SettingsStore;
use cadenza_core::settings::FileSettings;
use cadenza_core::sys::{StdFs, settings_path};
use cadenza_core::{Module, PRODUCT_NAME, Services};
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

/// Starts the IDE. The public binary passes no modules.
pub fn run(modules: Vec<Box<dyn Module>>) {
    let started = std::time::Instant::now();
    let debug = std::env::args().any(|a| a == "--debug");
    gpu::install_startup_panic_hook();
    // The first argument that is not a flag is the solution to open.
    let solution = std::env::args()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .map(|a| std::fs::canonicalize(&a).unwrap_or_else(|_| a.into()));
    let flag = |name: &str| std::env::args().any(|a| a == name);
    // The GPU is chosen before any window exists, so this one setting is read here, early.
    let prefer_igpu = flag(gpu::PREFER_IGPU_FLAG)
        || FileSettings::load(StdFs, settings_path().unwrap_or_default())
            .get()
            .prefer_integrated_gpu;
    let software = match gpu::check(flag(gpu::SOFTWARE_FLAG), prefer_igpu) {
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
            fonts::register(cx);
            gpui_component::init(cx);
            gpui_component::Theme::global_mut(cx).mono_font_family = fonts::CODE_FAMILY.into();
            // A blinking caret would redraw twice a second forever; keep it steady so idle is free.
            gpui_component::Theme::global_mut(cx).cursor_blink =
                gpui_component::input::CursorBlink::steady();
            actions::bind(cx);
            let bounds = Bounds::centered(
                None,
                size(px(theme::MAIN_WINDOW.0), px(theme::MAIN_WINDOW.1)),
                cx,
            );
            let opened = cx.open_window(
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
                    let shell = cx.new(|cx| {
                        shell::Shell::new(software, debug.then_some(started), solution.clone(), cx)
                    });
                    let handle = shell.read(cx).focus.clone();
                    window.focus(&handle, cx);
                    // Closing the window with unsaved files asks first (inline, no popup).
                    let closing = shell.clone();
                    window.on_window_should_close(cx, move |_, cx| {
                        closing.update(cx, |s, cx| s.allow_close(cx))
                    });
                    cx.new(|cx| gpui_component::Root::new(shell, window, cx))
                },
            );
            cx.spawn(async move |_| {
                if let Err(e) = opened.await {
                    eprintln!("{}\n{e:#}", cadenza_core::i18n::t("gpu.nodisplay.title"));
                    std::process::exit(1);
                }
            })
            .detach();
            cx.activate(true);
        });
}

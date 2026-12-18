//! Start-up graphics check. GPUI silently accepts a software renderer and picks a discrete GPU
//! over an integrated one, and it panics when no display library loads; Cadenza wants a plain
//! message instead, so it looks at the adapters first.

use std::sync::atomic::{AtomicBool, Ordering};

use cadenza_core::i18n::t;
use wgpu::{Backends, DeviceType, Instance, InstanceDescriptor};

pub const SOFTWARE_FLAG: &str = "--software-render";

pub enum Check {
    /// Run. `software` is true when the only adapter is a CPU renderer and the user allowed it.
    Run { software: bool },
    /// Print this and exit with status 1.
    Stop(String),
}

static WINDOW_UP: AtomicBool = AtomicBool::new(false);

/// Called once the first window exists: from then on panics are ordinary bugs.
pub fn window_is_up() {
    WINDOW_UP.store(true, Ordering::Relaxed);
}

/// Before the first window, any panic (e.g. libwayland missing) becomes a plain message, no backtrace.
pub fn install_startup_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if WINDOW_UP.load(Ordering::Relaxed) {
            default(info);
        } else {
            eprintln!(
                "{}\n{}\n({info})",
                t("gpu.nodisplay.title"),
                t("gpu.nodisplay.body")
            );
            std::process::exit(1);
        }
    }));
}

fn no_adapter_message() -> String {
    format!(
        "{}\n{}\n{}",
        t("gpu.none.title"),
        t("gpu.none.body"),
        t("gpu.none.software")
    )
}

pub fn check(allow_software: bool) -> Check {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none() {
        return Check::Stop(format!(
            "{}\n{}",
            t("gpu.nodisplay.title"),
            t("gpu.nodisplay.body")
        ));
    }
    let instance = Instance::new(InstanceDescriptor {
        backends: Backends::VULKAN | Backends::GL,
        ..InstanceDescriptor::new_without_display_handle()
    });
    let adapters: Vec<_> =
        gpui::block_on(instance.enumerate_adapters(Backends::VULKAN | Backends::GL))
            .iter()
            .map(|a| a.get_info())
            .collect();
    for a in &adapters {
        eprintln!(
            "cadenza: adapter found: {} ({:?}, {:?})",
            a.name, a.backend, a.device_type
        );
    }
    let hardware = |t: DeviceType| adapters.iter().any(|a| a.device_type == t);
    let has_hardware = adapters.iter().any(|a| a.device_type != DeviceType::Cpu);

    if !has_hardware {
        return if adapters.is_empty() || !allow_software {
            Check::Stop(no_adapter_message())
        } else {
            Check::Run { software: true }
        };
    }
    // Laptops with two GPUs: prefer the integrated one (GPUI would take the discrete one).
    // The user's own GPUI_DEVICE_ID always wins. GPUI falls back to another adapter if this one
    // cannot show the window.
    if std::env::var_os("GPUI_DEVICE_ID").is_none()
        && hardware(DeviceType::IntegratedGpu)
        && hardware(DeviceType::DiscreteGpu)
        && let Some(igpu) = adapters
            .iter()
            .find(|a| a.device_type == DeviceType::IntegratedGpu)
    {
        // Safety: called at start-up before any other thread of ours exists.
        unsafe { std::env::set_var("GPUI_DEVICE_ID", format!("{:04x}", igpu.device & 0xffff)) };
    }
    Check::Run { software: false }
}

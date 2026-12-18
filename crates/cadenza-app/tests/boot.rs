//! Boot smoke test: the real binary, with no usable graphics, must say so plainly and exit 1
//! (no panic, no backtrace). Works on machines without a GPU or display too.

use std::process::Command;

#[test]
fn boot_without_a_gpu_prints_a_plain_message_and_exits_1() {
    let out = Command::new(env!("CARGO_BIN_EXE_cadenza-app"))
        .env("VK_ICD_FILENAMES", "/nonexistent")
        .env("VK_DRIVER_FILES", "/nonexistent")
        .env("WAYLAND_DISPLAY", "cadenza-test-no-such-socket")
        .output()
        .expect("start cadenza-app");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("Cadenza") || err.contains("Vulkan"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
}

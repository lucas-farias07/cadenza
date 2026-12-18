//! Unix-only process handling: children run in their own process group so a timeout (or later a
//! cancel) can kill the whole tree, not just the first process.

use std::os::unix::process::CommandExt;
use std::process::Command;

pub fn own_process_group(cmd: &mut Command) {
    cmd.process_group(0);
}

/// Kills the group led by `pid` (SIGKILL).
pub fn kill_group(pid: u32) {
    // Safety: plain syscall with no memory arguments; a stale pid just fails with ESRCH.
    unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
}

/// Where Cadenza keeps its settings file: `$XDG_CONFIG_HOME/cadenza`, else `~/.config/cadenza`.
pub fn config_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("cadenza"))
}

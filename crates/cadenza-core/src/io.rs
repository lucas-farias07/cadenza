//! The only ways core reaches disk and processes, so tests can fake them.

use std::io;
use std::path::{Path, PathBuf};

pub trait FileSystem {
    fn read_to_string(&self, path: &Path) -> io::Result<String>;
    /// Must not lose the old file if the write fails (temp file + rename).
    fn write_atomic(&self, path: &Path, contents: &str) -> io::Result<()>;
    fn exists(&self, path: &Path) -> bool;
    /// Creates the folder and its parents (used for the settings folder, never for user files).
    fn create_dir_all(&self, path: &Path) -> io::Result<()>;
}

#[derive(Clone, Debug, Default)]
pub struct ProcessSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    /// The whole process group is killed when this passes. None = wait forever.
    pub timeout: Option<std::time::Duration>,
}

#[derive(Clone, Debug)]
pub struct ProcessOutput {
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub trait ProcessRunner {
    /// Runs to completion with stdin closed, so a command can never wait on a prompt.
    fn run(&self, spec: &ProcessSpec) -> io::Result<ProcessOutput>;
}

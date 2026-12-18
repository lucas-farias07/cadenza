//! Real implementations of the `io` traits. Anything that differs per operating system lives in
//! one submodule per OS (`unix.rs`; a Windows one arrives with that port, M10), nowhere else.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::io::{FileSystem, ProcessOutput, ProcessRunner, ProcessSpec};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as os;

/// The settings file path; None if the home directory is unknown.
pub fn settings_path() -> Option<std::path::PathBuf> {
    os::config_dir().map(|d| d.join("settings.toml"))
}

/// The real file system.
#[derive(Clone, Copy, Default)]
pub struct StdFs;

impl FileSystem for StdFs {
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        fs::read_to_string(path)
    }

    fn write_atomic(&self, path: &Path, contents: &str) -> io::Result<()> {
        // Write next to the real file (a symlink is followed, so it stays a symlink), flush to
        // disk, copy the old permissions, then rename over the original. On any error the
        // original stays. A read-only file is refused, not silently replaced.
        let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if let Ok(meta) = fs::metadata(&real)
            && meta.permissions().readonly()
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "file is read-only",
            ));
        }
        let name = real.file_name().ok_or(io::ErrorKind::InvalidInput)?;
        static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = real.with_file_name(format!(
            ".{}.cadenza-tmp-{}-{n}",
            name.to_string_lossy(),
            std::process::id()
        ));
        let result = (|| {
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            f.write_all(contents.as_bytes())?;
            f.sync_all()?;
            if let Ok(meta) = fs::metadata(&real) {
                fs::set_permissions(&tmp, meta.permissions())?;
            }
            fs::rename(&tmp, &real)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path)
    }
}

/// Runs real processes: stdin closed, output captured, optional timeout that kills the group.
#[derive(Clone, Copy, Default)]
pub struct StdProcess;

/// Reads a pipe into a shared buffer as data arrives, so the caller can stop waiting for EOF
/// (a background grandchild may hold the pipe open long after the child exited).
fn drain(mut pipe: impl Read + Send + 'static) -> Arc<Mutex<Vec<u8>>> {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let out = Arc::clone(&buf);
    std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        while let Ok(n) = pipe.read(&mut chunk) {
            if n == 0 {
                break;
            }
            out.lock()
                .expect("buffer lock")
                .extend_from_slice(&chunk[..n]);
        }
    });
    buf
}

fn text(buf: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8_lossy(&buf.lock().expect("buffer lock")).into_owned()
}

/// How long to keep collecting output after the child itself has exited.
const OUTPUT_GRACE: Duration = Duration::from_millis(300);

impl ProcessRunner for StdProcess {
    fn run(&self, spec: &ProcessSpec) -> io::Result<ProcessOutput> {
        let mut cmd = Command::new(&spec.program);
        cmd.args(&spec.args)
            .envs(spec.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &spec.cwd {
            cmd.current_dir(cwd);
        }
        os::own_process_group(&mut cmd);
        let mut child = cmd.spawn()?;
        let out = drain(child.stdout.take().expect("piped"));
        let err = drain(child.stderr.take().expect("piped"));
        let deadline = spec.timeout.map(|t| Instant::now() + t);
        let status = loop {
            if let Some(s) = child.try_wait()? {
                break s;
            }
            if deadline.is_some_and(|d| Instant::now() >= d) {
                os::kill_group(child.id());
                let _ = child.wait();
                return Err(io::Error::new(io::ErrorKind::TimedOut, "process timed out"));
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        // The child is gone; give its pipes a moment to deliver the rest, then stop waiting.
        std::thread::sleep(OUTPUT_GRACE.min(Duration::from_millis(50)));
        let settle = Instant::now() + OUTPUT_GRACE;
        while Instant::now() < settle
            && (Arc::strong_count(&out) > 1 || Arc::strong_count(&err) > 1)
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(ProcessOutput {
            status: status.code(),
            stdout: text(&out),
            stderr: text(&err),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cadenza-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn sh(script: &str, timeout: Option<Duration>) -> io::Result<ProcessOutput> {
        StdProcess.run(&ProcessSpec {
            program: "sh".into(),
            args: vec!["-c".into(), script.into()],
            timeout,
            ..Default::default()
        })
    }

    #[test]
    fn std_process_captures_output_and_closes_stdin() {
        let o = sh("echo hi; echo oops >&2; cat; exit 3", None).unwrap();
        assert_eq!(
            (o.status, o.stdout.as_str(), o.stderr.as_str()),
            (Some(3), "hi\n", "oops\n")
        );
    }

    #[test]
    fn std_process_timeout_kills_the_whole_group() {
        let t = Instant::now();
        let e = sh("sleep 30 & sleep 30", Some(Duration::from_millis(200))).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(t.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn std_fs_atomic_write_replaces_and_leaves_no_temp_file() {
        let d = temp_dir("atomic");
        let f = d.join("a.cs");
        fs::write(&f, "old").unwrap();
        StdFs.write_atomic(&f, "new").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "new");
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn std_fs_failed_write_keeps_original() {
        let d = temp_dir("fail");
        let f = d.join("a.cs");
        fs::write(&f, "old").unwrap();
        // A read-only original is refused and left as it was.
        let mut perm = fs::metadata(&f).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&f, perm).unwrap();
        let e = StdFs.write_atomic(&f, "new").unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(&f).unwrap(), "old");
        let mut perm = fs::metadata(&f).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        fs::set_permissions(&f, perm).unwrap();
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn std_fs_atomic_write_keeps_a_symlink_a_symlink() {
        let d = temp_dir("link");
        let real = d.join("real.toml");
        let link = d.join("link.toml");
        fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        StdFs.write_atomic(&link, "new").unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(&real).unwrap(), "new");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn std_process_returns_even_if_a_background_child_holds_the_pipe() {
        let t = Instant::now();
        let o = sh("sleep 5 & echo hi", Some(Duration::from_secs(10))).unwrap();
        assert_eq!(o.stdout, "hi\n");
        assert!(t.elapsed() < Duration::from_secs(3));
    }
}

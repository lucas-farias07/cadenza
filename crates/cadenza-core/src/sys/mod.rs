//! Real implementations of the `io` traits. Anything that differs per operating system lives in
//! one submodule per OS (`unix.rs`; a Windows one arrives with that port, M10), nowhere else.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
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
        // Write next to the target (same file system, so rename is atomic), flush to disk, copy
        // the old permissions, then rename over the original. On any error the original stays.
        let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
        let tmp = path.with_file_name(format!(".{}.cadenza-tmp", name.to_string_lossy()));
        let result = (|| {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(contents.as_bytes())?;
            f.sync_all()?;
            if let Ok(meta) = fs::metadata(path) {
                fs::set_permissions(&tmp, meta.permissions())?;
            }
            fs::rename(&tmp, path)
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

fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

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
        Ok(ProcessOutput {
            status: status.code(),
            stdout: out.join().unwrap_or_default(),
            stderr: err.join().unwrap_or_default(),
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
        // A directory where the temp file must go makes the write fail.
        fs::create_dir(d.join(".a.cs.cadenza-tmp")).unwrap();
        assert!(StdFs.write_atomic(&f, "new").is_err());
        assert_eq!(fs::read_to_string(&f).unwrap(), "old");
        fs::remove_dir_all(&d).unwrap();
    }
}

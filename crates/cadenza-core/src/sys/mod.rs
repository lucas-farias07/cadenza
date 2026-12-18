//! Real implementations of the `io` traits. Anything that differs per operating system lives in
//! one submodule per OS (`unix.rs`; a Windows one arrives with that port, M10), nowhere else.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::io::FileSystem;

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

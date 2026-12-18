//! Open documents: the single owner of text, version and dirty state. Views read from here and
//! send edits here; saving never loses the old file (see `FileSystem::write_atomic`).

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use crate::io::FileSystem;
use crate::services::DocumentStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocId(u64);

impl DocId {
    /// A number unique among documents of this store (for UI element ids).
    pub fn number(self) -> u64 {
        self.0
    }
}

/// How the file ended its lines when opened; restored on save. Text in memory always uses `\n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineEnding {
    Lf,
    Crlf,
}

struct Doc {
    path: PathBuf,
    text: String,
    version: u64,
    /// Hash of the text as last read or saved; `dirty` is whether the text differs from it.
    saved_hash: u64,
    dirty: bool,
    ending: LineEnding,
    bom: bool,
}

pub struct Documents<F: FileSystem> {
    fs: F,
    next: u64,
    docs: BTreeMap<DocId, Doc>,
}

impl<F: FileSystem> Documents<F> {
    pub fn new(fs: F) -> Self {
        Self {
            fs,
            next: 1,
            docs: BTreeMap::new(),
        }
    }
}

fn hash(text: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

const BOM: char = '\u{feff}';

impl<F: FileSystem> DocumentStore for Documents<F> {
    fn open(&mut self, path: &Path) -> io::Result<DocId> {
        if let Some((id, _)) = self.docs.iter().find(|(_, d)| d.path == path) {
            return Ok(*id);
        }
        let raw = self.fs.read_to_string(path)?;
        let bom = raw.starts_with(BOM);
        let raw = raw.strip_prefix(BOM).unwrap_or(&raw);
        // A file mixing endings is rewritten with the first one it used.
        let ending = match raw.find('\n') {
            Some(i) if i > 0 && raw.as_bytes()[i - 1] == b'\r' => LineEnding::Crlf,
            _ => LineEnding::Lf,
        };
        let text = if ending == LineEnding::Crlf {
            raw.replace("\r\n", "\n")
        } else {
            raw.to_string()
        };
        let id = DocId(self.next);
        self.next += 1;
        let saved_hash = hash(&text);
        self.docs.insert(
            id,
            Doc {
                path: path.to_path_buf(),
                text,
                version: 0,
                saved_hash,
                dirty: false,
                ending,
                bom,
            },
        );
        Ok(id)
    }

    fn text(&self, id: DocId) -> Option<&str> {
        self.docs.get(&id).map(|d| d.text.as_str())
    }

    fn path(&self, id: DocId) -> Option<&Path> {
        self.docs.get(&id).map(|d| d.path.as_path())
    }

    fn version(&self, id: DocId) -> Option<u64> {
        self.docs.get(&id).map(|d| d.version)
    }

    fn is_dirty(&self, id: DocId) -> bool {
        self.docs.get(&id).is_some_and(|d| d.dirty)
    }

    fn edit(&mut self, id: DocId, text: String) {
        if let Some(d) = self.docs.get_mut(&id)
            && d.text != text
        {
            d.dirty = hash(&text) != d.saved_hash;
            d.text = text;
            d.version += 1;
        }
    }

    fn save(&mut self, id: DocId) -> io::Result<()> {
        let Some(d) = self.docs.get_mut(&id) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "document is not open",
            ));
        };
        let mut out = String::with_capacity(d.text.len() + 3);
        if d.bom {
            out.push(BOM);
        }
        if d.ending == LineEnding::Crlf {
            out.push_str(&d.text.replace('\n', "\r\n"));
        } else {
            out.push_str(&d.text);
        }
        self.fs.write_atomic(&d.path, &out)?;
        d.saved_hash = hash(&d.text);
        d.dirty = false;
        Ok(())
    }

    fn close(&mut self, id: DocId) {
        self.docs.remove(&id);
    }

    fn open_ids(&self) -> Vec<DocId> {
        self.docs.keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    #[derive(Clone, Default)]
    struct FakeFs {
        files: Rc<RefCell<HashMap<PathBuf, String>>>,
        fail_write: Rc<RefCell<bool>>,
    }

    impl FileSystem for FakeFs {
        fn read_to_string(&self, p: &Path) -> io::Result<String> {
            self.files
                .borrow()
                .get(p)
                .cloned()
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
        }
        fn write_atomic(&self, p: &Path, c: &str) -> io::Result<()> {
            if *self.fail_write.borrow() {
                return Err(io::Error::other("disk full"));
            }
            self.files
                .borrow_mut()
                .insert(p.to_path_buf(), c.to_string());
            Ok(())
        }
        fn exists(&self, p: &Path) -> bool {
            self.files.borrow().contains_key(p)
        }
        fn create_dir_all(&self, _: &Path) -> io::Result<()> {
            Ok(())
        }
    }

    fn store(content: &str) -> (Documents<FakeFs>, FakeFs, DocId) {
        let fs = FakeFs::default();
        fs.files.borrow_mut().insert("a.cs".into(), content.into());
        let mut docs = Documents::new(fs.clone());
        let id = docs.open(Path::new("a.cs")).unwrap();
        (docs, fs, id)
    }

    #[test]
    fn document_store_edit_marks_dirty_and_save_clears() {
        let (mut d, fs, id) = store("class A {}\n");
        assert!(!d.is_dirty(id));
        d.edit(id, "class B {}\n".into());
        assert!(d.is_dirty(id));
        assert_eq!(d.version(id), Some(1));
        d.save(id).unwrap();
        assert!(!d.is_dirty(id));
        assert_eq!(fs.files.borrow()[Path::new("a.cs")], "class B {}\n");
    }

    #[test]
    fn document_store_undo_back_to_the_saved_text_is_clean() {
        let (mut d, _, id) = store("a");
        d.edit(id, "ab".into());
        assert!(d.is_dirty(id));
        d.edit(id, "a".into());
        assert!(!d.is_dirty(id));
    }

    #[test]
    fn document_store_keeps_crlf_and_bom() {
        let (mut d, fs, id) = store("\u{feff}a\r\nb\r\n");
        assert_eq!(d.text(id), Some("a\nb\n"));
        d.edit(id, "a\nc\n".into());
        d.save(id).unwrap();
        assert_eq!(fs.files.borrow()[Path::new("a.cs")], "\u{feff}a\r\nc\r\n");
    }

    #[test]
    fn document_store_failed_save_stays_dirty_and_keeps_file() {
        let (mut d, fs, id) = store("old");
        d.edit(id, "new".into());
        *fs.fail_write.borrow_mut() = true;
        assert!(d.save(id).is_err());
        assert!(d.is_dirty(id));
        assert_eq!(fs.files.borrow()[Path::new("a.cs")], "old");
    }

    #[test]
    fn document_store_open_twice_gives_same_id_and_missing_file_errors() {
        let (mut d, _, id) = store("x");
        assert_eq!(d.open(Path::new("a.cs")).unwrap(), id);
        assert!(d.open(Path::new("nope.cs")).is_err());
    }
}

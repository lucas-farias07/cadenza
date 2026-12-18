//! Settings: one plain TOML file, nothing hidden anywhere else. Every field has a default, so a
//! missing file, a missing key or a key from a newer version never stops Cadenza from starting.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::io::FileSystem;
use crate::services::SettingsStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub language: Language,
    pub menu_visible: bool,
    pub animations: bool,
    pub low_resource_mode: bool,
    pub ligatures: bool,
    /// Two-GPU machines: use the integrated GPU and never wake the discrete one. Read at start-up.
    pub prefer_integrated_gpu: bool,
    pub editor_font: String,
    pub ui_font: String,
    /// Language server to use per language (`csharp`, `fsharp`); read from M3 on.
    pub language_servers: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            language: Language::En,
            menu_visible: true,
            animations: false,
            low_resource_mode: false,
            ligatures: true,
            prefer_integrated_gpu: false,
            editor_font: "Cascadia Code".into(),
            ui_font: "Inter".into(),
            language_servers: BTreeMap::from([
                ("csharp".into(), "roslyn-language-server".into()),
                ("fsharp".into(), "fsautocomplete".into()),
            ]),
        }
    }
}

/// The settings file on disk.
pub struct FileSettings<F: FileSystem> {
    fs: F,
    path: PathBuf,
    current: Settings,
    /// Set when the file existed but could not be read; the original is copied to `.bak` before
    /// the first save so a hand-edited file is never lost.
    broken: bool,
    /// Why the file was not used (shown once in the UI).
    pub load_problem: Option<String>,
}

impl<F: FileSystem> FileSettings<F> {
    /// Reads the file. Missing = defaults, silently. Unreadable or invalid = defaults plus
    /// `load_problem`.
    pub fn load(fs: F, path: PathBuf) -> Self {
        let mut this = Self {
            current: Settings::default(),
            broken: false,
            load_problem: None,
            fs,
            path,
        };
        if this.fs.exists(&this.path) {
            let parsed = this
                .fs
                .read_to_string(&this.path)
                .map_err(|e| e.to_string())
                .and_then(|text| toml::from_str::<Settings>(&text).map_err(|e| e.to_string()));
            match parsed {
                Ok(s) => this.current = s,
                Err(e) => {
                    this.broken = true;
                    this.load_problem = Some(format!("{}: {e}", this.path.display()));
                }
            }
        }
        this
    }
}

impl<F: FileSystem> SettingsStore for FileSettings<F> {
    fn get(&self) -> &Settings {
        &self.current
    }

    fn set(&mut self, new: Settings) -> io::Result<()> {
        if self.broken {
            if let Ok(old) = self.fs.read_to_string(&self.path) {
                let mut bak = self.path.clone().into_os_string();
                bak.push(".bak");
                self.fs.write_atomic(&PathBuf::from(bak), &old)?;
            }
            self.broken = false;
        }
        if let Some(dir) = self.path.parent() {
            self.fs.create_dir_all(dir)?;
        }
        // Keep keys this version does not know (a newer Cadenza, or the user's own): start from
        // the file's table and overwrite only ours. Comments are not kept.
        let mut table = self
            .fs
            .read_to_string(&self.path)
            .ok()
            .and_then(|t| t.parse::<toml::Table>().ok())
            .unwrap_or_default();
        if let toml::Value::Table(ours) = toml::Value::try_from(&new).map_err(io::Error::other)? {
            table.extend(ours);
        }
        let text = toml::to_string_pretty(&table).map_err(io::Error::other)?;
        // The new values apply even if the disk write fails; the caller shows the error.
        self.current = new;
        self.fs.write_atomic(&self.path, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::Path;
    use std::rc::Rc;

    #[derive(Clone, Default)]
    struct FakeFs(Rc<RefCell<HashMap<PathBuf, String>>>);
    impl FileSystem for FakeFs {
        fn read_to_string(&self, p: &Path) -> io::Result<String> {
            self.0
                .borrow()
                .get(p)
                .cloned()
                .ok_or_else(|| io::ErrorKind::NotFound.into())
        }
        fn write_atomic(&self, p: &Path, c: &str) -> io::Result<()> {
            self.0.borrow_mut().insert(p.to_path_buf(), c.into());
            Ok(())
        }
        fn exists(&self, p: &Path) -> bool {
            self.0.borrow().contains_key(p)
        }
        fn create_dir_all(&self, _: &Path) -> io::Result<()> {
            Ok(())
        }
    }

    const PATH: &str = "/cfg/settings.toml";

    #[test]
    fn settings_roundtrip() {
        let fs = FakeFs::default();
        let mut s = FileSettings::load(fs.clone(), PATH.into());
        assert_eq!(*s.get(), Settings::default());
        let mut new = s.get().clone();
        new.theme = Theme::Light;
        new.language = Language::PtBr;
        new.menu_visible = false;
        new.editor_font = "Fira Code".into();
        new.language_servers
            .insert("csharp".into(), "omnisharp".into());
        s.set(new.clone()).unwrap();
        let again = FileSettings::load(fs, PATH.into());
        assert_eq!(*again.get(), new);
        assert!(again.load_problem.is_none());
    }

    #[test]
    fn settings_partial_file_fills_defaults_and_ignores_unknown_keys() {
        let fs = FakeFs::default();
        fs.0.borrow_mut()
            .insert(PATH.into(), "theme = \"light\"\nfuture_key = 1\n".into());
        let s = FileSettings::load(fs, PATH.into());
        assert_eq!(s.get().theme, Theme::Light);
        assert!(s.get().ligatures);
        assert!(s.load_problem.is_none());
    }

    #[test]
    fn settings_invalid_file_uses_defaults_reports_and_is_backed_up_before_saving() {
        let fs = FakeFs::default();
        fs.0.borrow_mut()
            .insert(PATH.into(), "theme = [oops".into());
        let mut s = FileSettings::load(fs.clone(), PATH.into());
        assert_eq!(*s.get(), Settings::default());
        assert!(s.load_problem.as_deref().unwrap().contains("settings.toml"));
        s.set(Settings::default()).unwrap();
        assert_eq!(
            fs.0.borrow()[Path::new("/cfg/settings.toml.bak")],
            "theme = [oops"
        );
    }

    #[test]
    fn settings_save_creates_the_missing_folder() {
        let dir =
            std::env::temp_dir().join(format!("cadenza-test-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("cadenza").join("settings.toml");
        let mut s = FileSettings::load(crate::sys::StdFs, path.clone());
        s.set(Settings::default()).unwrap();
        assert!(path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_save_keeps_unknown_keys() {
        let fs = FakeFs::default();
        fs.0.borrow_mut()
            .insert(PATH.into(), "future_key = 7\ntheme = \"light\"\n".into());
        let mut s = FileSettings::load(fs.clone(), PATH.into());
        let mut new = s.get().clone();
        new.menu_visible = false;
        s.set(new).unwrap();
        let text = fs.0.borrow()[Path::new(PATH)].clone();
        assert!(text.contains("future_key = 7"), "{text}");
        assert!(text.contains("menu_visible = false"));
    }
}

//! Service traits named by the architecture. Methods arrive with the milestone that needs them
//! (workspace M1, build M2, language M3, debugging M6, version control M5); `DocumentStore` and
//! `SettingsStore` get theirs in M1.

use std::io;
use std::path::Path;

use crate::document::DocId;
use crate::settings::Settings;
use crate::solution::{Solution, SolutionError};

/// Reads a solution and its projects.
pub trait SolutionService {
    fn load(&self, solution: &Path) -> Result<Solution, SolutionError>;
}
/// Owns every open document's text, version and dirty flag.
pub trait DocumentStore {
    /// Opens a file, or returns the id it already has.
    fn open(&mut self, path: &Path) -> io::Result<DocId>;
    fn text(&self, id: DocId) -> Option<&str>;
    fn path(&self, id: DocId) -> Option<&Path>;
    /// Counts edits since opening; a language server or view can tell if its copy is stale.
    fn version(&self, id: DocId) -> Option<u64>;
    fn is_dirty(&self, id: DocId) -> bool;
    /// Replaces the whole text (the view sends its current text); no-op if unchanged.
    fn edit(&mut self, id: DocId, text: String);
    /// Atomic write; on failure the old file and the dirty flag are untouched.
    fn save(&mut self, id: DocId) -> io::Result<()>;
    fn close(&mut self, id: DocId);
    fn open_ids(&self) -> Vec<DocId>;
}
pub trait BuildService {}
pub trait LanguageServer {}
pub trait Debugger {}
pub trait VersionControl {}
/// The one settings file.
pub trait SettingsStore {
    fn get(&self) -> &Settings;
    /// Applies and saves. The new values stay in effect even if the write fails (the error says so).
    fn set(&mut self, settings: Settings) -> io::Result<()>;
}

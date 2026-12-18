//! Service traits named by the architecture. Methods arrive with the milestone that needs them
//! (workspace M1, build M2, language M3, debugging M6, version control M5); `DocumentStore` and
//! `SettingsStore` get theirs in M1.

pub trait SolutionService {}
pub trait DocumentStore {}
pub trait BuildService {}
pub trait LanguageServer {}
pub trait Debugger {}
pub trait VersionControl {}
pub trait SettingsStore {}

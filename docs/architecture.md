# Architecture

## Style
Chosen by the user in the brief (the brief, restated per milestone in `docs/plans/`): a UI-free core of logic plus service traits (ports), a GPUI view layer, and a thin binary that wires everything in one place. Compile-time open core, not a plugin system.

## Overview
`cadenza-core` holds logic and the traits (`SolutionService`, `DocumentStore`, `BuildService`, `LanguageServer`, `Debugger`, `VersionControl`, `SettingsStore`, `FeatureGate`, plus `ProcessRunner` and `FileSystem`) with no UI dependency. `cadenza-ui` holds GPUI views and exposes `run(modules)`. `cadenza-app` calls `run(vec![])`. A future private `cadenza-pro` links the public crates and passes its own modules.

## Components
| Component | Responsibility | Location | Rigor |
|-----------|----------------|----------|-------|
| core traits and logic | workspace, build, language, debugging, VCS, settings | `crates/cadenza-core` | none |
| UI | views, theme, i18n, fonts, window | `crates/cadenza-ui` | none |
| binary | wiring, `run(vec![])` | `crates/cadenza-app` | none |

## Notes
- 2026-12-17: module seam = `Module::views() -> Vec<ViewSpec>`; `ViewSpec.build` is an opaque `Box<dyn Any>` that `cadenza-ui` downcasts in one function (`mount_modules`); a failed downcast logs and skips, never panics. Approved by user.

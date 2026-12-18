# M1 Open a solution, explorer, editor tabs, save, settings

## Goal
Open a .sln/.slnx, browse it, edit C# with highlighting in tabs, save safely, and keep settings in one plain-text file.

## Rigor
none - ordinary code.

## Tools
- Real impls of `FileSystem` (std) and `ProcessRunner` (std::process, stdin null, timeout, cancel, process-group kill).
- `dotnet sln list` and `dotnet msbuild -getItem/-getProperty` (no hand parsing of project files). Check flags against `dotnet msbuild -h` and `dotnet sln -h` on SDK 10, including .slnx support.
- Tree-sitter C#; settings as TOML in `$XDG_CONFIG_HOME/cadenza/settings.toml`.

## Steps
1. `DocumentStore`: single owner of open content and version; open, edit, dirty flag, save via temp file + rename (no data loss), line endings kept. Tests with fake `FileSystem`.
2. `SolutionService`: list projects of .sln/.slnx; per project, source files and TargetFramework(s) via msbuild; errors shown plainly (missing SDK/runtime named). Fixtures: small sln and slnx in `crates/cadenza-core/tests/fixtures`.
3. Net8/net9 best effort: check current support dates (do not promise before checking) and try fixture projects on both; report failures that are not tiny.
4. Explorer: virtualized tree (solution > project > folders > files), selection, expand state, open on click. Files tab only; Git tab arrives in M5.
5. Editor tabs: open, switch, close, dirty marker, save (Ctrl+S), save all, close-confirm inline (no popup windows). Highlighting from M0 spike wired to documents.
6. Settings: `SettingsStore` reads/writes one TOML file, nothing hidden elsewhere; settings page with animations (off), language servers per language, low-resource mode, ligatures, editor/UI font, theme, language (en/pt-BR), menu visibility. Applies immediately; remembered.
7. Menu bar: File Edit View Build Debug Tools Help, hideable via toolbar toggle, Alt shows temporarily; keyboard shortcuts for every toolbar action; theme toggle works light/dark.
8. Status bar: state, counts (0 for now), language version of the active file, .NET version from `dotnet --version`; plain message when no SDK.
9. [NOW] Milestone close: fmt, clippy, test, deny, perf vs targets and vs competitors on one solution, commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: document save/atomic, solution listing, settings round-trip pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core -- settings_roundtrip document_store solution_fixtures"`: named tests pass
  - update: cargo accepts one filter before `--` only; the filters go after `--`.
- `nix-shell project.nix --run "sh scripts/measure.sh"`: startup, idle CPU, RSS within targets

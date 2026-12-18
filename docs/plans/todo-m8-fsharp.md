# M8 F# (free tier): highlighting, compile order, language features, debug and tests

## Goal
F# is a first-class language in the free tier: ordered project files, FsAutoComplete features, the same build/run/debug/test as C#.

## Rigor
none - the `.fsproj` edit is the only risky part; offer the user `lean` for compile-order edits at the start of this milestone, do not assume it.

## Tools
- A permissively licensed Tree-sitter F# grammar crate (check availability and licence; if none fits, tell the user before choosing another approach).
- FsAutoComplete (`fsautocomplete` from Nix) over the same generic `LanguageServer` client; fantomas through FSAC formatting.
- Compile order from `dotnet msbuild -getItem:Compile` (ordered). The one allowed text edit of a project file: move/add/rename/remove `<Compile Include>` entries preserving the file's formatting.

## Steps
1. F# highlighting for `.fs`, `.fsi`, `.fsx` (Tree-sitter); works before FSAC is ready; a parse error never breaks the editor (test with broken files).
2. Explorer shows `.fsproj` files in compile order, never sorted.
3. Move up/down: minimal text edit of `<Compile>` lines; tests on fixtures with odd formatting (comments, conditions, Include with `..\`), diff must touch only moved lines; refuses and explains on constructs it cannot edit safely.
4. New / rename / delete update Compile entries and keep formatting (same editor of the project file); open documents follow renames.
5. FSAC config for the generic client: start only when an F# file is open and enabled in settings; status bar shows starting/ready/off/failed; diagnostics, completion, hover, definition, references, rename, format through the existing M3 code paths.
6. Language version in the status bar (F# version from the SDK).
7. Verify build, run, debug (netcoredbg) and tests on an F# fixture solution (xUnit or Expecto); fix F#-specific issues in the DAP/test parsers.
8. Public extension points only: confirm nothing Pro (FSI, inline types, new file above/below) is built; note the generic seams they will use.
9. Milestone close: fmt, clippy, test, deny, perf with FSAC (memory with and without), commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: compile-order edit and highlighting-on-broken-code tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test fsproj_edit"`: edits change only the intended lines
- `nix-shell project.nix --run "cargo test -p cadenza-core --test fsac_smoke -- --ignored"`: real FSAC returns a diagnostic and a hover on the fixture

# M2 Build, Rebuild, Clean, Run, Stop, output, clickable errors

## Goal
The toolbar's Build, Run and Stop work; Rebuild and Clean sit in the Build menu; output streams into the fixed bottom panel; diagnostics are parsed and clickable.

## Rigor
none - process control is straightforward; revisit `tla` only if Run/Stop/Build state races appear.

## Tools
- `BuildService` over `ProcessRunner`: `dotnet build`, `dotnet build --no-incremental`, `dotnet clean`, `dotnet run`.
- Low-resource flags: verify against current docs and `dotnet build -h` (`-nodeReuse:false`, `-p:UseSharedCompilation=false`, maybe `--disable-build-servers`); use what the docs confirm.
- Diagnostics parsed from MSBuild's canonical text format `path(line,col): error CS0000: msg`; no custom loggers.

## Steps
1. `BuildService`: one running job at a time, states (idle, building, running), cancel kills the process tree. Fake `ProcessRunner` tests for state transitions.
2. Output stream: line buffering, cap and virtualized list; ANSI stripped; spinner only while a job runs (and only if animations are on; otherwise static text).
3. Diagnostics parser (tests with real MSBuild samples, including warnings with project suffix `[proj.csproj]`); Errors tab with icon, code, message, `file:line`; click opens the file at the position.
4. Startup project selection for Run (default: first runnable project; choice remembered in settings); Run shows the app's stdout/stderr, no terminal input.
5. Status bar: state text, error and warning counts update from the build; editor shows squiggles from build diagnostics until the language server (M3) replaces them.
6. Low-resource mode applies the verified flags; measure build RSS with and without on a fixture solution and record in `docs/perf/m2.md`.
7. Menu and shortcuts: Build, Rebuild, Clean, Run, Stop bound and working; Stop is disabled-looking only when nothing runs (no greyed Pro items anywhere).
8. Milestone close: fmt, clippy, test, deny, perf, commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: state machine and diagnostics parser tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test build_fixture"`: builds a fixture console app and finds the planted CS error
- `nix-shell project.nix --run "dotnet build crates/cadenza-core/tests/fixtures/Hello -nodeReuse:false -p:UseSharedCompilation=false"`: low-resource flags accepted by the SDK

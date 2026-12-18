# M6 Debugging: breakpoints, stepping, locals, call stack

## Goal
Debug .NET apps with netcoredbg over DAP, and say plainly when the runtime makes stepping unreliable.

## Rigor
none - DAP session state is small; add `tla` only if the stop/continue state machine proves racy.

## Tools
- netcoredbg `--interpreter=vscode` over stdio; a minimal hand-written DAP message set with serde (initialize, launch, setBreakpoints, configurationDone, continue, next, stepIn, stepOut, pause, threads, stackTrace, scopes, variables, evaluate-free, disconnect, events stopped/output/terminated/exited).
- No vsdbg, no C# Dev Kit.
- netcoredbg issue #266 (runtime-async, .NET 11, `next` over a suspending await): verified OPEN on 2026-12-17; re-check at this milestone.

## Steps
1. Spike: run netcoredbg by hand against a fixture app; record launch args, working directory and env needed; check `netcoredbg --help` flags used.
2. `Debugger` trait and DAP client with fake-adapter tests (event ordering, request/response matching).
3. Debug button: build first, find the output path via msbuild `-getProperty:TargetPath`, launch under netcoredbg; Stop ends the session and process.
4. Breakpoints: toggle in the gutter (F9); sent on start and live; where they are stored is a user decision (default: memory only, nothing hidden outside the settings file). Ask before persisting.
5. Run control: continue, step over/in/out, pause (F5/F10/F11/Shift+F11), current-line highlight.
6. Panels in the bottom area: Call Stack (click jumps), Locals (lazy-expanding tree). Output keeps showing program output.
7. Runtime-async detection (net11 target or `Features=runtime-async=on`, read via msbuild): show a plain notice in the debug panel and status bar that stepping over `await` is unreliable (issue #266), and do not fail silently.
8. Exceptions and exits reported plainly (stopped on exception, exit code).
9. Milestone close: fmt, clippy, test, deny, perf, commit, hand-verify list (hit a breakpoint, step, inspect locals), STOP.

## Verify
- `.claude/tools/mise-run test`: DAP client and fake-adapter tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test netcoredbg_smoke -- --ignored"`: breakpoint hit and a local read on a fixture app
- `nix-shell project.nix --run "netcoredbg --help"`: flags used exist

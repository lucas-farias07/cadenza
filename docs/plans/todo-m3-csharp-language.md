# M3 C# language server: diagnostics, completion, hover, definition, references, rename, format

## Goal
Roslyn's language server gives a real C# editing experience without ever making typing wait.

## Rigor
none - protocol client; latency is measured, not proven.

## Tools
- Microsoft.CodeAnalysis.LanguageServer (roslyn-ls from Nix) over stdio with `lsp-types` and one generic `LanguageServer` client driven by a per-language config (command, args, languageId, extensions, init options). No C# names outside that config.
- Check `roslyn-ls --help` for the pipe/stdio flags and the required solution/project open notification (it is custom, not standard LSP).

## Steps
1. Spike: start roslyn-ls on a fixture solution by hand, record the exact launch args, init options and the open notification; write them in `docs/architecture.md` notes.
2. Generic `LanguageServer` client: framing, request ids, cancellation (`$/cancelRequest`), shutdown, crash handling with a plain status message, restart on user request. Fake-server tests.
3. Lifecycle: start only when the first C# file opens and only if enabled in settings; warm up after the solution loads (never before); status bar shows starting / ready / off / failed with the reason.
4. Document sync: didOpen/didChange (incremental if the server supports it)/didSave/didClose from `DocumentStore` versions.
5. Diagnostics: publish -> Errors tab and squiggles; replace build-only squiggles.
6. Completion: request on trigger, filter the received list locally while typing, re-request only if `isIncomplete`, cancel stale requests, fetch docs (`resolve`) only for the highlighted item; log request-to-popup time to `docs/perf/m3.md`.
7. Hover, go to definition (including metadata-as-source if the server returns it; otherwise tell the user), find references (list in a panel), rename (apply workspace edits across files via `DocumentStore`), format document/selection.
8. Low-resource mode: analyze open files only (find the real Roslyn option; verify, do not guess).
9. Per-language off switch: with it off, highlighting and basic editing still work.
10. Milestone close: fmt, clippy, test, deny, perf (typing latency with server busy), commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: client, fake-server, local filtering and edit-application tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test roslyn_smoke -- --ignored"`: real roslyn-ls opens the fixture, returns a known diagnostic and a completion
- `nix-shell project.nix --run "roslyn-ls --help"`: flags used in step 1 exist

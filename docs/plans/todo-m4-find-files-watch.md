# M4 Find file, find in files, new file/class, file watching

## Goal
Move around a large solution fast, create files, and notice changes made outside the IDE.

## Rigor
none - ordinary code.

## Tools
- `ignore` (gitignore-aware walk), `grep-searcher`, `grep-regex` (ripgrep library crates, no bundled rg).
- `notify` for file events (check licence: CC0/MIT/Apache allowed); debounce in our code.
- Simple subsequence scoring for find-file (no new dependency unless it measures too slow).

## Steps
1. Find file (Ctrl+P): index from the solution's file list and `ignore` walk; fuzzy match; open on Enter; list virtualized.
2. Find in files: streaming results through a channel, grouped by file, virtualized, regex/case/whole-word options, results capped with a visible "N more" line; a new search cancels the previous one. Test cancellation.
3. New file / new class: dialog inline in the explorer; class template uses file-scoped namespace derived from folder and RootNamespace (read with msbuild `-getProperty`); adds nothing to the project for SDK-style (globbing).
4. Explorer actions: new folder, rename, delete (confirm inline), reveal; keep open documents in sync with renames.
5. File watching: watch the solution root, ignore `bin/ obj/ .git/`, debounce ~200 ms, refresh the explorer; reload unmodified open documents; for modified ones show an inline "changed on disk" bar (keep mine / reload), no popup.
6. Idle check: watching must not wake the UI when nothing changes; measure.
7. Milestone close: fmt, clippy, test, deny, perf on a large solution (find in files over ~100k lines), commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: search, cancel, template and debounce tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core search_cancel stale_results_dropped"`: stale searches never emit results
- `nix-shell project.nix --run "sh scripts/measure.sh --idle-watch"`: idle CPU stays near zero while watching

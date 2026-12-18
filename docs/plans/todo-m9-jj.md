# M9 jj support (optional before launch: ask the user before starting; must not delay launch)

## Goal
Repos with a `.jj` folder get a jj tab using jj's own terms (changes, bookmarks, no staging), behind the same `VersionControl` trait.

## Rigor
none - CLI wrapper; templates give parseable output.

## Tools
- `jj` CLI via `ProcessRunner`; jj is pre-1.0: read `jj --help` and subcommand help of the installed version (Nix has 0.48.0) and parse only template output (`jj log -T ...`, `jj status`, `jj bookmark list -T ...`).
- Never run a git command that modifies a jj repo.

## Steps
1. Ask the user whether to do this before launch or after; do not start otherwise.
2. Version check: warn plainly on unsupported versions; missing jj says so and the IDE keeps working.
3. Detect `.jj`; tab shows icon + "jj" (replaces the Git tab for that repo; colocated repos use jj, git is read-only).
4. State: current change and its files (template output, tests with recorded fixtures).
5. Operations: describe, new, squash, log (virtualized), undo, bookmark create/move, `jj git fetch`, `jj git push`.
6. Reuse diff view, margin marks, explorer marks, conflict view and debounced refresh from M5; resolve conflicts through jj's conflict markers.
7. Milestone close: fmt, clippy, test, deny, commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: template parser tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test jj_temp_repo -- --ignored"`: describe, new, squash, undo on a real temp jj repo, no git mutation
- `nix-shell project.nix --run "jj --version"`: version recorded in the plan notes

# M5 Git integration

## Goal
Everyday git from the IDE, safely: status, stage, commit, sync, branches, history, diffs, margin marks, conflicts.

## Rigor
none - parsers and CLI wrappers, tested against real temp repos; Rigor `lean` is not justified.

## Tools
- `VersionControl` trait; `GitCli` over `ProcessRunner`. Env: `GIT_TERMINAL_PROMPT=0`, stdin null, `GIT_SSH_COMMAND="ssh -o BatchMode=yes"`, so a command can never hang on a prompt.
- `git status --porcelain=v2 -z --branch`; `git log` with a fixed `--format`; `git diff` for hunks.
- `similar` crate (Apache-2.0) for the side-by-side/unified diff view and margin hunks.

## Steps
1. `VersionControl` trait (state, stage, unstage, commit, fetch, pull, push, branches, switch, create, log, diff, discard) and `GitCli`. If git is missing, say so and keep the IDE working.
2. Parser for porcelain v2 -z (renames, untracked, ignored, conflicts, branch ahead/behind); tests from real repo fixtures.
3. Left pane gets the Git tab (icon + title): branch, changed files, stage/unstage, commit message box, commit; fetch/pull/push (never force); switch/create branch; history list (virtualized).
4. Safety: discard asks inline confirmation; pull refuses on a dirty conflicting tree with the git message shown; credentials only through the user's helpers/SSH keys.
5. Diff in an editor tab: side-by-side or unified toggle; opened from a changed file.
6. Marks: changed files in the explorer; changed lines in the editor margin (added/modified/removed) computed off the UI thread.
7. Conflicts: list conflicted files; editor shows ours/theirs blocks with accept ours / theirs / both and manual edit; mark resolved = stage.
8. Refresh: file-watch events debounced; no polling.
9. Milestone close: fmt, clippy, test, deny, perf (status on a large repo), commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: parser, safety and temp-repo tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "cargo test -p cadenza-core --test git_temp_repo"`: stage, commit, branch, conflict flows on a real temp repo
- `nix-shell project.nix --run "cargo test -p cadenza-core git_never_prompts"`: a push to an unreachable authenticated remote fails fast instead of hanging

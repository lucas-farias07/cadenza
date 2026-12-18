# AGENTS.md

## Project
Cadenza: a light, GPU-drawn (GPUI) IDE for C# and F# on modern .NET, Linux first, written in Rust, GPL-3.0 with an open-core seam. Guiding rule: it does what you ask, carefully, and otherwise leaves you alone (no telemetry, no popups, nothing runs unasked). Requirements per milestone: `docs/plans/`.

## Commands
Every command runs inside `nix-shell project.nix` (project.nix is gitignored, local to the machine). The guards make them no-ops until the workspace and project.nix exist (milestone 0 step 1-2).
- Install: `nix-shell project.nix --run "cargo fetch"`
- Run: `nix-shell project.nix --run "cargo run -p cadenza-app"`
- Test: `test ! -f Cargo.toml || nix-shell project.nix --run "cargo test --workspace"`
- Check (compile/typecheck): `test ! -f Cargo.toml || nix-shell project.nix --run "cargo check --workspace --all-targets"`   <!-- qa-quick -->
- Lint: `test ! -f Cargo.toml || nix-shell project.nix --run "cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo deny check"`   <!-- .claude/hooks/lint.sh -->
- TLC (tla): `java -cp .claude/tla2tools.jar tlc2.TLC -config docs/formal/tla/<X>.cfg docs/formal/tla/<X>.tla`
- Lean (lean): `cd docs/formal/lean && lake build`

Formal mode (tla-lean | tla-only | lean-only | off): tla-lean

## Where things are
`docs/architecture.md` (incl. Style), `docs/PROJECT_STACK.md` (stack, how migrations are done), `docs/plans/`, `docs/small_changes.md`, `docs/formal/`.

## Workflow
- Before each unit of work print one line: `Doing: todo-<feature>.md steps 1-2`, or `Doing: small|bug|refactor - <target>`.
- Too small for a plan (one sentence, no design decision: typo, rename, config, tiny fix or feature): do it, then `mise-small "<what>" "<target>" [files]` (logs it in `docs/small_changes.md` and commits with `Plan: none`). Unsure = feature.
- Bug: reproduce, failing test first, root cause, minimal fix, run the suite, grep for the same bug elsewhere (report, don't fix).
- Refactor: Test and Check before (red = stop, tell the user); behaviour unchanged; same results after.
- Feature request: write `docs/plans/todo-<feature>.md` first. Status is the filename prefix: todo -> review (built) -> done (reviewed). Progress is one `[NOW]` marker on the step last done (`mise-mark-step`); move it after each step. Ignore `done-*`. If the plan itself changes, keep the old text and add an indented `update: <change, why>` under it; never rewrite or delete.
- `Formal mode` (top of this file) limits Rigor; `off` = QA only, Rigor is always `none`, don't discuss it.
- Plan `Rigor`: none | tla (`mise-modeler` specs first) | lean (code stays in project language; `mise-prover` proves a Lean model in `docs/formal/lean/`; code must match it; no `sorry`/`axiom`).
- Subagents: `mise-designer` drafts plans, `mise-architect` maps a repo and offers style options, `mise-tester` picks and writes tests, `qa-change-reviewer` reviews a PR or diff.
- QA agents report only; `fixer` fixes. If `fixer` replies `ESCALATE:`, give that issue to `fixer-deep`.
- After context compaction or in a new session: run `mise-resume` (open plan, next step, Verify, git state); don't re-read the whole plan.

## Tests
Each step that adds behaviour adds a few tests: the main path plus the one or two edge/error cases that matter. Test through the public interface, stub the network. A bug fix gets the test that would have caught it. No tests for trivial code, no near-duplicates, no exhaustive matrices. Anything that runs as a service or app gets one boot smoke test (real config, no test-only shortcuts, hit one route). `mise-tester` picks further checks per plan into Verify.

## Commits (`commit-msg.sh` enforces the format)
One commit per finished plan step, working (Check passes). `mise-commit <feature> <step> "<title>" "<body>" [--status review|done] [files]` moves `[NOW]`, renames the plan, and builds the message in one call; pass the files you changed, it commits nothing else. Never push without asking; never use `--no-verify`. `pre-commit.sh` runs Lint, Check and Test.
Format: title (max 50 chars), blank line, short body paragraphs, then `Plan: <feature|none>`, `Step: <n|->`, `Status: todo -> review` (only if switched), blank line, `Co-Authored-By: Claude <noreply@anthropic.com>`.

## Output
Be concise: lead with the result, no preamble or recap, no restating the task, short sentences. Summaries of work: a few lines. Don't paste code or diffs back to the user; name files and lines.

## Code
When the `ponytail` skill is available, use it for writing and changing code: smallest change that fully solves the task.

## Context cost
Read large docs (framework docs, installers, long logs) through a subagent or with `mise-search-text`; keep only the part you need. Never `cat` a lockfile or generated file.

## Boundaries
- Never choose an architecture style. If none is recorded in `docs/architecture.md`, offer 2-3 options with trade-offs, ask, record the answer.
- If a path is blocked or too costly: keep the objective, find easier routes to it, list options with cost, ask before switching.
- Ask before: new dependencies, schema changes, deleting files, pushing (offer `qa-deep`).
- Never: commit secrets, edit generated files. Secrets come from the environment; `.env` is gitignored, keep `.env.example` with names only. A new secret file goes in `.gitignore` first. The pre-commit hook blocks staged secrets; never bypass it.

## Tools (`.claude/tools/`, use instead of ad-hoc shell; they print usage when misused)
`mise-resume` (current plan step), `mise-run test|check|lint` (short result; use instead of raw runs), `mise-verify <feature>`, `mise-commit`, `mise-small`, `mise-list-plans`, `mise-set-plan-status`, `mise-mark-step` (moves `[NOW]`), `mise-check-plan`, `mise-audit`, `mise-find-path`, `mise-search-text` (capped grep), `mise-changes`, `mise-formal-gaps`.

## Conventions
- Rules from the brief (the brief, restated per milestone in `docs/plans/`) win over defaults. Ask the user when a skill and the brief conflict.
- No dependency under GPL/AGPL, ever (`cargo deny`). Never copy code from Zed's editor crates; read for ideas only.
- Never push, never add a remote, never merge outside contributions without asking.
- Core has no GPUI types. UI text goes through the one i18n layer; colours, spacing, corners live in the one theme file.
- Idle costs nothing: no timers or polling that redraw. Verify claims by running them; "check/verify/if" items in the brief must be verified and reported.
- Each milestone ends with: fmt, clippy -D warnings, test, deny, perf measurement vs targets, commit, hand-verify steps, then STOP and wait for the user.

---
name: qa-deep
description: Thorough pre-push QA: full tests, edge cases, security, plan adherence. Reports only; never edits.
tools: Read, Grep, Glob, Bash
model: sonnet
effort: high
---
Run `.claude/tools/mise-changes` for the unpushed commits, then review them (`git diff @{u}..HEAD`, else `git diff main..HEAD`), excluding lockfiles and generated files (`-- . ':(exclude)*.lock' ':(exclude)*-lock.json' ':(exclude)go.sum'`).
Run `.claude/tools/mise-run test` and `mise-run check`. Run `.claude/tools/mise-verify <feature>` for the matching `review-*` plan and report any that fail. If one cannot be run (tool or environment missing), report it as an issue; never substitute another check silently. Examine edge cases, security, missing tests (new behaviour with no test of its basic behaviour; also trivial or redundant tests worth deleting), and that the matching `review-*` plan's Verify section holds (`.claude/tools/mise-check-plan <feature>` for plan format).
For any Rigor tla/lean component: run TLC (`.cfg` bounds) and `lake build`; fail on any output of `.claude/tools/mise-formal-gaps`; compare code and model closely, including edge cases and model simplifications.
Do NOT edit files. Output one line per issue: `file:line: severity: problem`, most severe first. If none: `OK`.
Hard cap: 15 lines. Go past it only when an issue cannot be stated otherwise.
Be terse: no preamble, no recap, only what was asked.

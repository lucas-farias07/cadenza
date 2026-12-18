# M7 NuGet (CLI) and the test runner

## Goal
Manage packages and run tests from the IDE using only the `dotnet` CLI, for C# and F# projects.

## Rigor
none - CLI wrappers and JSON/TRX parsing with fixtures.

## Tools
- `dotnet package search --format json`, `dotnet package list --format json` (`--outdated`, `--vulnerable`, `--deprecated`), `dotnet package add`, `dotnet package remove`. Check each against `dotnet package -h` on the installed SDK; if one differs, use what exists and tell the user.
- `dotnet test` (`--list-tests`, `--filter`, `--logger trx`); check how .NET 10 handles VSTest vs Microsoft.Testing.Platform runners and support both if cheap.
- XML parsing for TRX with a small permissively licensed crate (e.g. quick-xml, MIT); ask before adding it.

## Steps
1. `NuGetService`: search, list installed, list outdated/vulnerable/deprecated, add, remove, over `ProcessRunner`; nothing touches nuget.org until the user opens the panel and searches. Central Package Management and private feeds are left to the CLI.
2. NuGet panel opens in an editor tab: search box, results (virtualized), installed list per project with outdated/vulnerable/deprecated marks, install/update/remove buttons; errors from the CLI shown verbatim.
3. Tests tab in the left pane: discover with `dotnet test --list-tests` (or the runner's equivalent), tree of projects > classes > tests.
4. Run all, run selected, run failed; stream output; parse TRX into pass/fail/skip with durations; counts in the status bar.
5. Jump to failing code from the stack trace line of a failed test; open file at line.
6. F# and C# fixtures both discover and run (xUnit/NUnit/MSTest at least one).
7. Milestone close: fmt, clippy, test, deny, perf, commit, hand-verify list, STOP.

## Verify
- `.claude/tools/mise-run test`: JSON and TRX parser tests pass
- `.claude/tools/mise-run lint`: clean
- `nix-shell project.nix --run "dotnet package search --format json --take 1 Newtonsoft.Json"`: JSON flag exists (needs network; run only by hand)
- `nix-shell project.nix --run "cargo test -p cadenza-core --test dotnet_test_fixture -- --ignored"`: discovers and runs fixture tests, one planted failure reported

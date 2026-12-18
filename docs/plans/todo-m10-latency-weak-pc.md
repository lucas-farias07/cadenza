# M10 Latency and weak-PC pass, comparison, requirements, credits

## Goal
Find and fix what is slow in our code, report what is not, compare against C#Studio, Rider and VS Code, and publish only measured requirements.

## Rigor
none - measurement work.

## Tools
- `scripts/measure.sh` (startup, idle CPU, RSS with GPU-path memory separate), the `--fps` HUD, request-to-popup logs from M3.
- A large open-source .NET solution as the reference (user picks, or I propose one); a 2-core/4 GB VM (no-adapter message and llvmpipe only) and the user's oldest real hardware for numbers.
- `cargo-zigbuild` targeting glibc 2.27.

## Steps
1. Choose and record the reference solution and the machine list with the user.
2. Use every feature on the large solution; list every interactive action over ~100 ms with timing and where it goes: our code, GPUI, a language server, MSBuild, netcoredbg, git/jj. Table in `docs/perf/m10.md`.
3. Fix what is ours; for the rest, report and suggest a setting (low-resource mode, language server off).
4. Targets check: window visible ~1 s, keystroke-to-pixel <33 ms, idle CPU ~0, IDE RSS <200 MB (with and without language servers, GPU-path memory separate), no UI-thread work >50 ms (add a debug-only long-task log).
5. Comparison vs C#Studio, Rider and VS Code on the same solution: startup, memory, latency. A regression over 10% against the previous milestone fails the milestone; losing to a competitor is reported, not hidden.
6. Build the Linux release with cargo-zigbuild against glibc 2.27; run it on the oldest machine and a distro with old glibc.
7. README: measured minimum requirements only (Vulkan version and GPU generation actually seen, cores, RAM, disk), graphics requirement stated plainly; remove "early development" only if the user says so.
8. Credits page (fonts, key crates) and licence files checked; `cargo deny check` passes; confirm no Pro code, tests or secrets in the public repo.
9. Windows: not in the launch milestones; ask the user whether and when to schedule a port (DirectX 11).
10. Milestone close: fmt, clippy, test, deny, commit, hand-verify list, STOP. Launch = M0-M8 + M10.

## Carried over from the M0/M1 performance QA (design needed, so not patched early)
- Per keystroke the text is copied three times and hashed (~2 ms/MB). Make the editor own the text; `Documents` takes a snapshot only at save and for the dirty check.
- Large-file mode: build the editor off the UI thread, no highlighting or line numbers past a size, and lift the 10 MB open limit set in `tabs.rs` only once memory per MB is measured (the editor takes ~70x the file size today).
- `prefer_integrated_gpu`: `set_var`/`remove_var` in `gpu.rs` run after driver threads may exist. Re-exec Cadenza with the variable set instead, and strip it from child process environments.
- Parallel, cancellable project loading (one `dotnet msbuild` per project, serial today).

## Verify
- `.claude/tools/mise-run lint`: clean
- `.claude/tools/mise-run test`: green
- `nix-shell project.nix --run "cargo deny check"`: licences, bans, advisories pass
- `nix-shell project.nix --run "cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.27 -p cadenza-app"`: builds against glibc 2.27
- `nix-shell project.nix --run "sh scripts/measure.sh --full"`: numbers recorded in `docs/perf/m10.md`

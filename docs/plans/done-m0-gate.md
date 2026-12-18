# M0 Gate: workspace, seam, window, hardware spike

## Goal
Prove GPUI can carry Cadenza: build clean, show the dummy main window fast, highlight a huge C# file, draw ligatures, idle at ~0 CPU, and fail politely with no GPU. Stop and wait for the user's approval at the end. If GPUI fails the spike, stop and report: the alternative is Iced.

## Rigor
none - ordinary code and measurements.

## Tools
- `project.nix` (gitignored) + `nix-shell project.nix --run "..."`: rust (rustc, cargo, clippy, rustfmt, rust-analyzer), pkg-config, mold, dotnetCorePackages.sdk_10_0 (+ runtime if fsautocomplete needs it), roslyn-ls, fsautocomplete, fantomas, netcoredbg, git, jujutsu, vulkan-tools, vulkan-loader, mesa, wayland/X11/xkbcommon/fontconfig/freetype libs (per GPUI README), cargo-deny, cargo-zigbuild. Env: LD_LIBRARY_PATH for vulkan-loader, DOTNET_ROOT=<sdk>/share/dotnet, NUGET_PACKAGES and DOTNET_CLI_HOME in `.dotnet-local`.
- gpui 0.3.0 + gpui-component 1.0.0 (pinned with `=`), tree-sitter + tree-sitter-c-sharp, `gpui-fps` (debug flag only). Read current GPUI/gpui-component docs and examples before UI code; never copy Zed editor crates.
- `cargo-deny` allowlist: MIT, Apache-2.0, BSD-*, ISC, MPL-2.0, Unicode-*, Zlib, CC0-1.0, OFL-1.1 (fonts); deny GPL/AGPL.

## Steps
1. Environment: write `project.nix`; run vulkaninfo, dotnet --version, cargo --version through it; confirm each Nix attribute and that fsautocomplete runs (needs .NET 10 runtime?). Add `rust-toolchain.toml`, `deny.toml`, `.dotnet-local` handling.
   update: Rust is pinned by nixpkgs (rustc 1.99.1) and by `rust-version` in Cargo.toml, not rust-toolchain.toml (would fight Nix). The Roslyn binary is `roslyn-language-server` (also `Microsoft.CodeAnalysis.LanguageServer`), not `roslyn-ls`. mesa is not in the shell path (duplicates /run/opengl-driver layers); `CADENZA_LVP_ICD` points at llvmpipe for no-GPU tests.
2. Workspace and seam: crates `cadenza-core`, `cadenza-ui`, `cadenza-app`. Core: `Module`, `ViewSpec`, `Slot`, `FeatureGate` (allows all), empty service traits from the brief, `ProcessRunner`, `FileSystem`. UI: `run(Vec<Box<dyn Module>>)` with `mount_modules` (one downcast, log and skip on mismatch). App: `run(vec![])`. Test: a fake module's views are mounted; a bad downcast does not panic.
   update: nixpkgs rustc 1.99.1 cannot build gpui 0.3.0 (`trim_prefix` unstable), so project.nix pins oxalica/rust-overlay (rev d7247da) with stable 1.100.1; workspace `rust-version = "1.100"`. gpui needs `gpui_platform` (features wayland, x11) for `application()`. gpui-component is added back in step 5 (editor spike) with its `tree-sitter-csharp` feature; its editor is ropey + tree-sitter. Our crates are `publish = false` and cargo-deny ignores private crates.
3. Theme and i18n: one `theme` file (light and dark; dark = bg #2B2E33, panes #1E2024, borders #474C55, text #E3E5E9, selection #2F4A70; status green #2A7048 light / #2F7A50 dark; 1px borders, corners <=2px, no shadow/alpha) and one `i18n` file (en default, pt-BR) with a test that every key exists in both. Product name defined once.
4. Main window with dummy data matching the HTML reference: menu row, toolbar (menu toggle, Build, Run, Debug, Stop, theme), left tabs (Files, Git), file tree (virtualized list), editor tabs, bottom Errors/Output tabs (fixed), status bar. Idle redraw only on change; animations off.
5. Editor spike: evaluate gpui-component's code editor with Tree-sitter C# on a generated ~50k-line C# file: open time, scroll frame times, keystroke-to-pixel, only visible lines coloured, parse off UI thread. Record numbers in `docs/perf/m0.md`. If it misses targets, tell the user before switching to ropey.
   update: spike result: the gpui-component editor meets the targets on machine A (see docs/perf/m0.md), so no ropey editor is needed. Spike lives behind `cadenza-app --editor-spike`; it is a measurement tool and may be removed after M0.
6. Fonts: embed Cascadia Code (R/B/I) and Inter (R/B) with licence files in `fonts/`; credits page text. Test `calt` toggle in GPUI; render `|>`, `->`, `<-`, accented pt-BR text, and a long F# pipeline in both fonts. If the toggle fails, add Cascadia Mono and switch files. System-font fallback for CJK/missing glyphs.
7. Graphics: detect no adapter and show a clear message naming `vulkaninfo --summary` (no panic, no blank window); software-renderer flag with visible slow warning; check whether GPUI can prefer the integrated GPU and log the chosen adapter; no buffers larger than the window.
   update: the no-adapter message is printed to stderr (exit 1), not shown in a window: without a GPU there is nothing to draw it with. Whether to also try a desktop dialog (zenity/kdialog) is the user's call.
8. Measurements (`scripts/measure.sh`): time to visible window, idle CPU over 60 s, RSS with GPU-path memory reported separately, frame HUD behind `--fps`.
   - update: the flag is `--debug` (first-frame log plus frame-time readout); `gpui-fps` was not needed.
   Run on this machine and on the user's oldest real hardware (user must name it); VM only for the no-adapter message and llvmpipe. Record the glibc 2.27 `cargo-zigbuild` result.
9. README and About text: C# and F#, "early development" line, plain graphics requirement (only what was seen to run). Give the user the GitHub About text to paste; do not push.
10. [NOW] Gate: fmt, clippy -D warnings, test, deny; commit; hand-verify list; STOP and wait for approval.

## Verify
- `.claude/tools/mise-run lint`: fmt, clippy and deny pass
- `.claude/tools/mise-run test`: seam and i18n tests pass
- `nix-shell project.nix --run "cargo deny check licenses bans"`: no GPL/AGPL
- `VK_ICD_FILENAMES=/nonexistent nix-shell project.nix --run "cargo run -q -p cadenza-app" 2>&1 | grep -q 'vulkaninfo --summary'`: no-adapter message appears
- `nix-shell project.nix --run "sh scripts/measure.sh"`: prints startup ms, idle CPU %, RSS MB

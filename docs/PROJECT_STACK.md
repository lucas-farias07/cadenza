# Project stack

- Language / runtime: Rust stable (current edition), pinned in `rust-toolchain.toml`; .NET SDK 10 for the projects Cadenza opens
- Package manager: cargo workspace (`crates/cadenza-core`, `cadenza-ui`, `cadenza-app`); Nix (`project.nix`, gitignored) for the toolchain
- Frameworks and key libraries: gpui 0.3.0 + gpui-component 1.0.0 (pin exact), tree-sitter (C#, F# grammars), ropey (only if gpui-component's editor fails the spike), lsp-types, grep-searcher/grep-regex/ignore, tokio only behind core traits if needed
- External tools (CLI, not shipped): dotnet, roslyn-ls, fsautocomplete, fantomas, netcoredbg, git, jj
- Datastore: none. Settings = one plain-text file in the user's config dir
- Test tool / lint tool / type check: cargo test, clippy -D warnings, rustfmt, cargo-deny (licence allowlist)
- CI / deploy: none yet. Linux binary built against glibc 2.27 with cargo-zigbuild (milestone 0 check, 10)
- Migrations: none
- Conventions: core reaches disk/processes only through `FileSystem`/`ProcessRunner`; traits only where the brief lists them; one wiring place; tests next to code, fakes for the two traits

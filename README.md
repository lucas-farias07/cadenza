# Cadenza

A light, focused IDE for C# and F# on modern .NET. All the IDE. None of the orchestra.

Cadenza does what you ask, carefully, and otherwise leaves you alone: no telemetry, no popups, nothing runs unasked.

**Status: early development.** Only a window with placeholder content exists today. It cannot open or build a project yet.

## Requirements
Linux with a Vulkan-capable GPU driver. Expected to work on GPUs from 2015 onwards and 4+ GB of RAM; not yet tested on that kind of hardware.
Without a usable GPU driver Cadenza prints a message and exits (`--software-render` allows the slow CPU renderer).

## Build
Rust 1.100 or newer. `cargo run --release -p cadenza-app`. On NixOS, use `nix-shell project.nix` (you write your own; it is not in the repo).

## Licence
GPL-3.0. See `LICENSE`.

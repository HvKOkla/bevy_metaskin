
# AGENTS.md

This file provides instructions and context for AI coding agents working on `bevy_metaskin`.

## Project overview

`bevy_metaskin` is an **experimental R&D prototype** for subsurface scattering (SSS) and skin rendering in [Bevy](https://bevyengine.org).

- Status: early pre-release, unstable API, research prototype
- Goal: lightweight, shader-based skin rendering that scales from integrated/mid-range GPUs to dedicated GPUs
- Scope: skin shading only — not a game engine, not a MetaHuman replacement
- License: Apache-2.0
- See also: `README.md`, `docs/research.md`, `AI_POLICY.md`, `SECURITY.md`

## Core constraints

- Rust stable, edition `2024`
- Bevy `0.20`
- Shaders in WGSL
- Must remain lightweight and usable on integrated/mid-range GPUs
- Quality tiers: `Low` / `Medium` / `High` (auto-detected at startup)
- No heavy ML, no external runtime services, no cloud dependencies
- Keep dependencies minimal

## Non-goals (do not implement unless explicitly requested)

- Full game engine features
- Hair, eyes, facial capture, full avatar pipeline
- Complete editor / UI framework
- Production-ready stability guarantees
- Replacing jemalloc/mimalloc or custom global allocators
- Adding new top-level crates or repositories

## Repository layout

- `src/lib.rs` — plugin entry, public API, resources (`MetaskinPlugin`, `MetaskinSettings`, `SkinQuality`)
- `src/detection.rs` — GPU adapter detection and quality tier selection
- `src/shaders/` — WGSL shaders (create when adding material code)
- `examples/demo.rs` — minimal runnable demo
- `docs/research.md` — R&D notes: papers, parameters, benchmarks, limitations
- `README.md` — public-facing docs
- `Cargo.toml` — crate manifest
- `AI_POLICY.md`, `SECURITY.md` — governance and security

## Useful commands

```powershell
cargo check
cargo build --release
cargo run --example demo
cargo test
cargo fmt
cargo clippy --all-targets
```

If `unsafe` is introduced:

```powershell
cargo +nightly miri test
```

## Build caching

Bevy has a large dependency graph. Agents may use `sccache` if available:

```powershell
cargo install sccache
$env:RUSTC_WRAPPER = "sccache"
```

Do not add `sccache` as a Cargo dependency; it is an external compiler wrapper.

## Coding conventions

- Follow `rustfmt`.
- Keep `clippy` clean (address warnings when practical).
- Keep dependencies minimal; do not add crates without a clear need.
- Document all public API items with `///` doc comments.
- Prefer small, composable functions and simple data structures.
- Avoid premature abstraction, generic frameworks, or macro-heavy code.
- No `unsafe` unless strictly necessary. If used, include a `// SAFETY:` comment explaining invariants.
- Do not perform large refactors or unrelated cleanups unless explicitly requested.
- Do not modify `Cargo.lock` unless dependencies change.
- Do not add CI workflows or repo-level config without explicit approval.

## Bevy / rendering rules

- Target Bevy `0.20` explicitly; be careful with API changes across Bevy versions.
- Shaders must be WGSL.
- Any expensive rendering pass must be:
  - optional (quality tier),
  - half-resolution or otherwise scaled when possible,
  - documented with its performance cost.
- Low quality must remain compatible with integrated GPUs.
- Avoid touching Bevy’s renderer internals unless required.
- Keep per-frame allocations minimal; prefer reusable buffers/resources.
- Prefer LUT / pre-integrated approximations over full-res screen-space passes for Low tier.

## R&D policy

- Experimental code is acceptable; undocumented magic is not.
- Document papers, parameters, trade-offs and limitations in `docs/research.md`.
- Performance-related changes should include benchmarks or at least clear measurements (FPS, GPU time, hardware tested).
- Prefer small, testable bricks over large speculative systems.
- Be honest about scope: this is a prototype, not a MetaHuman competitor.
- Do not promise visual results that cannot be reproduced on mid-range hardware.

## Agent workflow

1. Read this file, `README.md`, and `docs/research.md` before making changes.
2. State a short plan before modifying multiple files.
3. Make small, focused diffs.
4. Update `README.md` / `docs/research.md` when public API or behavior changes.
5. Add or update an example/test when relevant.
6. Do not introduce new top-level directories or crates without explicit approval.
7. Before finishing, verify:
   - `cargo check` passes
   - `cargo fmt --check` passes
   - no new warnings if practical
   - docs updated if API changed
```
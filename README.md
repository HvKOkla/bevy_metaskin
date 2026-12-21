
# Bevy Metaskin

[![license](https://img.shields.io/badge/license-Apache--2.0-blue)](#license)
[![status](https://img.shields.io/badge/status-experimental-orange)](#)

MetaHuman-inspired skin rendering experiments for [Bevy](https://bevyengine.org).

> [!WARNING]
> This is an **experimental R&D prototype**, not a production-ready plugin. The API will change, and some visual artifacts are expected.

## Features

- Screen-space subsurface scattering (SSS) for skin.
- Thickness map support (ears, nose, eyelids).
- Procedural micro-details (pores, veins) with distance falloff.
- Automatic GPU quality detection (`Low`, `Medium`, `High`).
- Scales from integrated GPUs to high-end cards without manual tuning.
- Minimal dependencies, shader-based, no CPU simulation.
- Benchmarks and before/after comparisons in [`docs/research.md`](docs/research.md).

## Getting Started

Check out the [`demo`](examples/demo.rs) example:

```powershell
cargo run --example demo
```

The plugin auto-detects the GPU quality tier on startup. You can override it with `MetaskinSettings`:

```rust
use bevy::prelude::*;
use bevy_metaskin::{MetaskinPlugin, MetaskinSettings, SkinQuality};

App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins(MetaskinPlugin)
    .insert_resource(MetaskinSettings {
        quality: SkinQuality::High,
        auto_detect: false,
    })
    .run();
```

Have any questions or ideas? Open an issue or start a discussion on GitHub.

## Ecosystem

Right now this crate is standalone. It is designed to be extended with external plugins or backends as the R&D progresses.

> [!WARNING]
> Ensure that your `bevy_metaskin` version matches your Bevy version according to semantic versioning.

#### Rendering backends

- [`bevy_metaskin`](https://github.com/HvKOkla/bevy_metaskin) — built-in wgpu/Bevy renderer (default).

#### Experimental modules

- Thickness map support (in progress).
- Procedural pores (planned).
- Screen-space SSS (planned for `v0.2`).

## Bevy compatibility

| bevy   | bevy_metaskin |
| ------ | ------------- |
| 0.20.0 | 0.1.x         |

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
```
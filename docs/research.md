# Research Notes — bevy_metaskin

> Status: placeholder for `v0.1.0-alpha`. No SSS implementation yet.
> This file will track papers, parameters, benchmarks, and limitations as the prototype evolves.

## Scope

Perceptually convincing skin rendering for Bevy, scalable from integrated/mid-range GPUs to dedicated GPUs.

## Quality tiers (planned)

| Tier   | Technique                         | Target hardware        |
|--------|-----------------------------------|------------------------|
| Low    | Pre-integrated SSS (LUT)          | Integrated GPUs        |
| Medium | Screen-space SSS (half-res, low taps) | Mid-range GPUs     |
| High   | Screen-space SSS (half-res, more taps) | Dedicated GPUs     |

## References (planned)

- Penner & Borshukov (2011), *Pre-Integrated Skin Shading*
- Jimenez et al. (2015), *Separable Subsurface Scattering*
- Thickness map / curvature-based SSS notes (TBD)

## Current status (`v0.1.0-alpha`)

- Minimal `MetaskinPlugin` and `MetaskinSettings`
- GPU quality auto-detection (`Low` / `Medium` / `High`)
- No material, no shader, no SSS yet

## Known limitations

- API is unstable
- No benchmarks yet
- No thickness maps or micro-details

## Next steps

1. `SkinMaterial` + base PBR shader
2. Pre-integrated SSS (LUT) for Low tier
3. Thickness map support
4. Benchmarks on integrated vs dedicated GPUs
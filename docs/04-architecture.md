# 04 — Architecture

See [`architecture.md`](architecture.md) for detailed notes.

- **`crates/colors-core`** (lib `color`) — all colour math: parsing,
  conversions (RGB/HSL/HCL/OKLCH/CMYK), luminance/contrast, palette
  generation, bundled Figma palette data. No I/O, no CLI concerns.
- **`crates/colors-cli`** — clap CLI over `colors-core`: argument parsing,
  `--json`/`--swatch` formatting, exit codes.
- **`crates/colors-wasm`** — `#[wasm_bindgen]` facade → `wasm-pack` emits
  `pkg/` consumed by the landing app as `@colors/wasm`.
- **`packages/landing`** — Next.js static export; `/app/<slug>` registry in
  `src/components/color-tools/index.ts` maps slugs to tools that call
  `@colors/wasm`.
- **Editor extensions** (`packages/extensions/*`) reuse the core via WASM
  or CLI.
- **Dependency rule:** CLI/WASM/extensions never reimplement math —
  `colors-core` is the single source.

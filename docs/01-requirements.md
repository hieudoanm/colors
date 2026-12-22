# 01 — Requirements

## Functional requirements

- **FR-1** `convert <color>` → HEX/RGB/HSL/HCL/OKLCH/CMYK + luminance.
- **FR-2** Direct input commands: `rgb`, `hsl`, `hcl`, `oklch`, `cmyk`.
- **FR-3** `palette <base> [-s scheme] [-n count]` — harmonious palettes
  (analogous etc.).
- **FR-4** `figma hex <hex>` — closest Figma named color + palette;
  `figma palettes` — browse all bundled Figma palettes.
- **FR-5** `random [n] [--seed s]` — reproducible random colors.
- **FR-6** `--json` machine-readable output and `--swatch` ANSI preview on
  every command.
- **FR-7** WASM build exposes `open-colors-core` to the browser; landing
  `/app/<slug>` tools call it client-side.
- **FR-8** Editor extensions for VS Code, Zed, JetBrains.

## Non-functional requirements

- **NFR-1** Single static binary, zero runtime dependencies, fully offline.
- **NFR-2** Prebuilt releases for macOS arm64/amd64 and Linux x86_64.
- **NFR-3** `cargo test --workspace` green; 80% coverage gate on lines and
  functions for new/changed code.
- **NFR-4** Rebuild `open-colors-wasm/pkg` before landing builds after touching
  `open-colors-core`/`open-colors-wasm`.

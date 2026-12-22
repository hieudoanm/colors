# 06 — API Specification

## CLI

| Command                                         | Purpose                       |
| ----------------------------------------------- | ----------------------------- |
| `open-open-colors convert <color>`              | All models + luminance        |
| `open-open-colors rgb                           | hsl                           | hcl | oklch | cmyk …` | Convert from a specific model |
| `open-open-colors palette <base> [-s S] [-n N]` | Palette around a base color   |
| `open-open-colors figma hex <hex>`              | Closest Figma color + palette |
| `open-open-colors figma palettes`               | List bundled Figma palettes   |
| `open-open-colors random [n] [--seed S]`        | Random colors                 |

Global flags: `--json`, `--swatch`. Exit non-zero on parse errors.

## WASM (`@open.colors/wasm`)

`wasm_bindgen` exports over `open-colors-core` — the same functions the CLI
calls; landing `/app` tools consume this package.

# 06 — API Specification

## CLI

| Command                        | Purpose                                   |
| ------------------------------ | ----------------------------------------- |
| `colors convert <color>`       | All models + luminance                    |
| `colors rgb|hsl|hcl|oklch|cmyk …` | Convert from a specific model          |
| `colors palette <base> [-s S] [-n N]` | Palette around a base color       |
| `colors figma hex <hex>`       | Closest Figma color + palette            |
| `colors figma palettes`        | List bundled Figma palettes               |
| `colors random [n] [--seed S]` | Random colors                             |

Global flags: `--json`, `--swatch`. Exit non-zero on parse errors.

## WASM (`@colors/wasm`)

`wasm_bindgen` exports over `colors-core` — the same functions the CLI
calls; landing `/app` tools consume this package.

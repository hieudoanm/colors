# colors

[![CI](https://github.com/hieudoanm/colors/actions/workflows/ci-cli.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/colors/actions/workflows/ci-cli.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Topics: `color`, `palette`, `design-tokens`, `rust`, `cli`

Color conversion and palette generation, locally.

![colors — convert colors and generate palettes from the terminal](assets/demo/gif/demo.gif)

**Live demo:** [colors landing page](https://hieudoanm.github.io/colors/)

- Convert between HEX, RGB, HSL, HCL, OKLCH and CMYK from the terminal.
- Generate harmonious palettes from a single base color.
- Look up Figma palettes and pick the closest named colour for any hex.
- Pick random colors with RGB preview.
- One small static binary — no runtime dependencies, fully offline.
- Browser playground at `/app/` on the landing page, plus VS Code, Zed and
  JetBrains extensions.

## Features

- Single static binary; prebuilt releases for macOS (arm64/amd64) and Linux (x86_64).
- Cargo workspace with focused crates: `colors-core` (conversions, palette math, Figma data)
  and `colors-cli` (clap CLI), plus a `colors-wasm` browser build.
- `--json` output on every command for scripting; `--swatch` for ANSI previews.
- CI builds, tests, publishes the `latest` GitHub release, and deploys the landing page.

## Get Started

```bash
# install from a prebuilt release binary (falls back to source build)
curl -fsSL https://raw.githubusercontent.com/hieudoanm/colors/master/scripts/install.sh | bash

# or from a local checkout
./scripts/install-local.sh
```

Both install to `~/.local/bin` by default; override with `INSTALL_DIR`.

### Build from source

```bash
cargo build --release        # also prints the binary size
./target/release/colors --version
cargo test --workspace
```

### Convert

```bash
colors convert "#ff5733"     # -> HEX, RGB, HSL, HCL, OKLCH, CMYK + luminance
colors rgb 255 87 51        # -> HEX, HSL, HCL, OKLCH, CMYK
colors hsl 11 100 60        # -> HEX, RGB, HCL, OKLCH, CMYK
```

### Palette, Figma & random

```bash
colors palette "#6366f1" -s analogous -n 5   # tonal palette around a base color
colors figma hex "#be185d"                  # closest Figma colour + palette
colors figma palettes                       # browse every Figma palette
colors random 5                             # five random colors
colors random 3 --seed 7 --json             # reproducible, machine-readable
```

## Repository layout

```text
crates/
  colors-core/    # conversions, palette math, embedded Figma palette data
  colors-cli/     # `colors` binary (clap)
  colors-wasm/    # wasm-bindgen build consumed by the web playground
packages/
  landing/        # Next.js static site: landing + /app playground + /docs
  extensions/     # VS Code, Zed and JetBrains extensions over colors-wasm
scripts/          # install.sh / install-local.sh / svg-to-png.sh / sync-assets.sh
assets/           # branding + demo assets (svg → png via svg-to-png.sh)
docs/             # usage.md (full CLI reference), development.md
```

Editor extensions (`packages/extensions/`) run the same conversion engine in
the editor via the WASM build — pick a color under the cursor and see HEX/RGB/
HSL/OKLCH/CMYK instantly.

## Documentation

- [Usage](docs/usage.md) — full CLI reference
- [Development](docs/development.md) — build and layout notes
- [Contributing](CONTRIBUTING.md)

## License

[MIT](LICENSE)

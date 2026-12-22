# open.colors — latest build

Color conversion and palette generation from the terminal: HEX, RGB, HSL,
HCL, OKLCH and CMYK conversions, tonal palettes from a base color, and
random color picking. Single static Rust binary, fully offline. Commands:
`convert`, `rgb`, `hsl`, `hcl`, `oklch`, `cmyk`, `palette`, `random`, `figma`
(closest-match lookup and palette browsing over bundled Figma palette data).

## Download

| Platform            | Asset                                         |
| ------------------- | --------------------------------------------- |
| Linux x86_64        | `cli-open-colors-x86_64-unknown-linux-gnu`    |
| Linux ARM64         | `cli-open-colors-aarch64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-open-colors-aarch64-apple-darwin`        |
| macOS Intel         | `cli-open-colors-x86_64-apple-darwin`         |
| Windows x86_64      | `cli-open-colors-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `cli-open-colors-aarch64-pc-windows-msvc.exe` |

No runtime dependencies.

## Install from source

```sh
git clone https://github.com/hieudoanm/open.colors
cd open.colors
cargo build --release     # binary: target/release/open-colors (prints size)
./scripts/install-local.sh # install to ~/.local/bin
```

## Quick start

```sh
open-colors convert "#ff5733"
open-colors palette "#6366f1"
open-colors random 5
open-colors figma "blue"        # closest Figma palette match
```

Global flags: `--json` (`-j`) and `--swatch`. Palette/random commands accept
`--seed` for deterministic output.

## Repository layout

Cargo workspace (`resolver = "2"`, MIT):

- `crates/open-colors-core` — package `open-colors-core`, lib name `color`. Colour math
  only: parsing, conversions, luminance/contrast, palette generation, seeded
  random colours, `figma/` module with generated `data.rs`.
- `crates/open-colors-cli` — package `open-colors-cli`, binary `open-colors`. clap derive
  (`Cli`), one `Args`/`run()` per subcommand, `build.rs` stamps `BUILD_TIME`.
- `crates/open-colors-wasm` — package `open-colors-wasm` (pnpm `@open.colors/wasm`),
  wasm-bindgen exports for browser use (`wasm32-unknown-unknown`).
- `packages/landing/` — Next.js 16 static-export site; `/app/<slug>/`
  browser tools that call `open-colors-core` through `@open.colors/wasm`.
- `packages/extensions/editors/{vscode,zed,jetbrains}` — editor extensions
  (VS Code, Zed, JetBrains/IntelliJ).
- `assets/` — branding + demo media.
- `scripts/install.sh`, `scripts/install-local.sh` — installers.
- `docs/` — `usage.md` (CLI reference), `development.md` (build/layout).

## Commands

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all -- --check
cargo llvm-cov --workspace --fail-under-lines 80 --fail-under-functions 80
make build|test|coverage|clippy|fmt|run|install|clean

# Landing page (Node 26 + pnpm 12):
pnpm install
pnpm --filter @open.colors/wasm run build:wasm
pnpm --filter @open.colors/landing dev|lint|typecheck|build
```

## Documentation

- [README](https://github.com/hieudoanm/open.colors#readme)
- [Usage](https://github.com/hieudoanm/open.colors/blob/master/docs/usage.md)

## Contributing

- Keep crates lean; one responsibility each; errors are `Result<_, String>`
- Lib crates keep short lib names (`color`) while package names carry the
  `colors-` prefix
- Deterministic output: same seed produces same colours on every platform
- Diagnostics go to stderr; stdout carries only command output
- Keep line and function coverage at or above 80% per crate
- `open-colors-wasm` exports return `JsValue` strings holding serialized JSON
- Update `README.md`, `docs/`, and the landing page demo output when
  behaviour changes

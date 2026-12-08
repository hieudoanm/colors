# colors — latest build

Color conversion and palette generation from the terminal: HEX, RGB, HSL,
HCL, OKLCH and CMYK conversions, tonal palettes from a base color, and
random color picking. Single static Rust binary, fully offline. Commands:
`convert`, `rgb`, `hsl`, `hcl`, `oklch`, `cmyk`, `palette`, `random`, `figma`
(closest-match lookup and palette browsing over bundled Figma palette data).

## Download

| Platform            | Asset                                    |
| ------------------- | ---------------------------------------- |
| Linux x86_64        | `cli-colors-x86_64-unknown-linux-gnu`    |
| Linux ARM64         | `cli-colors-aarch64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-colors-aarch64-apple-darwin`        |
| macOS Intel         | `cli-colors-x86_64-apple-darwin`         |
| Windows x86_64      | `cli-colors-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `cli-colors-aarch64-pc-windows-msvc.exe` |

No runtime dependencies.

## Install from source

```sh
git clone https://github.com/hieudoanm/colors
cd colors
cargo build --release     # binary: target/release/colors (prints size)
./scripts/install-local.sh # install to ~/.local/bin
```

## Quick start

```sh
colors convert "#ff5733"
colors palette "#6366f1"
colors random 5
colors figma "blue"        # closest Figma palette match
```

Global flags: `--json` (`-j`) and `--swatch`. Palette/random commands accept
`--seed` for deterministic output.

## Repository layout

Cargo workspace (`resolver = "2"`, MIT):

- `crates/colors-core` — package `colors-core`, lib name `color`. Colour math
  only: parsing, conversions, luminance/contrast, palette generation, seeded
  random colours, `figma/` module with generated `data.rs`.
- `crates/colors-cli` — package `colors-cli`, binary `colors`. clap derive
  (`Cli`), one `Args`/`run()` per subcommand, `build.rs` stamps `BUILD_TIME`.
- `crates/colors-wasm` — package `colors-wasm` (pnpm `@colors/wasm`),
  wasm-bindgen exports for browser use (`wasm32-unknown-unknown`).
- `packages/landing/` — Next.js 16 static-export site; `/app/<slug>/`
  browser tools that call `colors-core` through `@colors/wasm`.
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
pnpm --filter @colors/wasm run build:wasm
pnpm --filter colors-landing dev|lint|typecheck|build
```

## Documentation

- [README](https://github.com/hieudoanm/colors#readme)
- [Usage](https://github.com/hieudoanm/colors/blob/master/docs/usage.md)

## Contributing

- Keep crates lean; one responsibility each; errors are `Result<_, String>`
- Lib crates keep short lib names (`color`) while package names carry the
  `colors-` prefix
- Deterministic output: same seed produces same colours on every platform
- Diagnostics go to stderr; stdout carries only command output
- Keep line and function coverage at or above 80% per crate
- `colors-wasm` exports return `JsValue` strings holding serialized JSON
- Update `README.md`, `docs/`, and the landing page demo output when
  behaviour changes

# Development

## Layout

Cargo workspace (`resolver = "2"`, `workspace.package.version = 0.0.1`,
MIT):

| Crate                     | Package                | Purpose                                                                                                       |
| ------------------------- | ---------------------- | ------------------------------------------------------------------------------------------------------------- |
| `crates/open-colors-core` | `open-colors-core`     | Colour math: parsing, conversions, palettes, seeded random, Figma data (`figma/` module, generated `data.rs`) |
| `crates/open-colors-cli`  | `open-colors-cli`      | clap CLI; binary name `open-colors`; `build.rs` stamps `BUILD_TIME` for `--version`                           |
| `crates/open-colors-wasm` | `open-colors-wasm`     | wasm-bindgen exports for browser use                                                                          |
| `packages/landing`        | `@open.colors/landing` | Next.js 16 static-export site (own AGENTS.md)                                                                 |
| `assets/`                 | —                      | branding + demo SVG sources and generated media                                                               |

Lib crates keep short lib names (`color`) while package names carry the
`colors-` prefix — preserve both.

## Commands

```sh
cargo build --release        # binary: target/release/open-colors (prints size)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make build|test|clippy|fmt|run|install|clean

# landing
pnpm install
pnpm --filter @open.colors/landing dev|lint|typecheck|build   # static export -> out/
```

Git hooks (installed by `pnpm install` via `prepare`): `.husky/pre-commit`
runs lint-staged, `.husky/commit-msg` runs commitlint (Conventional Commits).

## Conventions

- Colour math lives in `open-colors-core` only; the CLI formats and dispatches.
- Deterministic output: `palette`/`random` accept `--seed`; the same seed
  must produce the same colours on every platform.
- Diagnostics go to stderr; stdout carries only command output.
- clap owns usage errors (exit 2) and help/version (exit 0); runtime errors
  exit 1.
- `--version` prints `open-open-open-colors <ver> (build <ts>)` — install scripts parse it;
  do not change the format.
- Figma palette data in `open-colors-core/src/figma/data.rs` is generated — edit
  the source data, not the generated file.
- Tests: `crates/*/tests/` for integration, `#[cfg(test)]` modules for unit
  tests (parsing, conversions round-trips, palette ordering).

## CI

`.github/workflows/ci-cli.yaml`: `cli-quality` (fmt + clippy + test on
ubuntu) and `cli-build` (release matrix: macOS arm64/x86_64, Linux x86_64,
Windows x86_64 → `cli-open-colors-*` artifacts). `.github/workflows/ci-landing.yaml`:
`wasm-build` (open-colors-wasm → `pkg/` artifact) then `landing-build`
(typecheck/lint/`next build` → Pages artifact) and `landing-deploy` on
`master` (GitHub Pages, base path `/open.colors/`). `ci-release.yaml` recreates
the `latest` GitHub release from `RELEASE.md`.

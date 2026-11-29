# Contributing to colors

Thanks for contributing to colors, a Rust CLI for color conversion and
palette generation: HEX/RGB/HSL/HCL/OKLCH/CMYK conversions, tonal palettes,
and random color picking — all offline, in a single static binary.

## Repository layout

- `crates/colors-core` — color math: parsing, conversions, palette
  generation (lib name `color`).
- `crates/colors-cli` — CLI binary `colors`: clap args + orchestration.
- `packages/landing/` — Next.js static-export landing page (GitHub Pages).
- `assets/` — branding SVGs/PNGs and demo media (see `assets/AGENTS.md`).
- `scripts/` — install helpers.

## Setup

```bash
git clone https://github.com/hieudoanm/colors.git
cd colors
cargo build --release
```

No runtime dependencies. Node 26 + pnpm 12 are needed only for the landing
page and git hooks.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Frontend (landing): `pnpm install && pnpm --filter colors-landing lint`

## Conventions

- Keep crates lean; one responsibility each; errors are `Result<_, String>`.
- Lib crates keep short lib names while package names carry the `colors-`
  prefix — preserve both.
- Colour math lives in `colors-core` only; the CLI crate formats and
  dispatches, it does not reimplement conversions.
- Diagnostics/progress go to stderr; stdout carries only command output.
- `--json` (`-j`) is a global flag on every command — thread it down to
  leaf `run()` functions.
- Update `README.md`, `docs/`, and the relevant crate README/AGENTS when
  behaviour changes; keep the landing page demo output in sync with real
  CLI output.

## Git hooks

`.husky/pre-commit` runs lint-staged (prettier + rustfmt); `.husky/commit-msg`
runs commitlint (Conventional Commits — `type(scope): subject`).

## License

By contributing, you agree that your contributions will be licensed under the
repository license in [`LICENSE`](LICENSE).

# AGENTS.md — crates/open-colors-cli (`open-colors`)

The `open-colors` binary: clap derive CLI over `open-colors-core` — `convert`, `rgb`,
`hsl`, `hcl`, `oklch`, `cmyk`, `palette`, `random`, `figma`. Global `--json`
(`-j`) and `--swatch` flags; `build.rs` stamps `BUILD_TIME` for `--version`
(`open-open-open-colors <ver> (build <ts>)` — parsed by install scripts, do not change).

## Commands

```bash
cargo run -p open-colors-cli -- --help
cargo test -p open-colors-cli
```

## Conventions

- Diagnostics go to stderr; stdout carries only command output.
- clap owns usage errors (exit 2) and help/version (exit 0); runtime errors
  exit 1.
- Release artifacts are named `cli-open-colors-<target>` — keep names in sync
  with CI and `scripts/install.sh`.

## Validation

`cargo test -p open-colors-cli` + workspace clippy/fmt clean.

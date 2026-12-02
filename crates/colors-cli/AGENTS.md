# AGENTS.md — crates/colors-cli (`colors`)

The `colors` binary: clap derive CLI over `colors-core` — `convert`, `rgb`,
`hsl`, `hcl`, `oklch`, `cmyk`, `palette`, `random`, `figma`. Global `--json`
(`-j`) and `--swatch` flags; `build.rs` stamps `BUILD_TIME` for `--version`
(`colors <ver> (build <ts>)` — parsed by install scripts, do not change).

## Commands

```bash
cargo run -p colors-cli -- --help
cargo test -p colors-cli
```

## Conventions

- Diagnostics go to stderr; stdout carries only command output.
- clap owns usage errors (exit 2) and help/version (exit 0); runtime errors
  exit 1.
- Release artifacts are named `cli-colors-<target>` — keep names in sync
  with CI and `scripts/install.sh`.

## Validation

`cargo test -p colors-cli` + workspace clippy/fmt clean.

# AGENTS.md — crates/open-colors-core (`color`)

Colour math only: parsing (hex/rgb/hsl/hcl/oklch/cmyk strings), conversions
between RGB/HSL/HCL/OKLCH/CMYK, luminance/contrast, palette generation, seeded
random colours, and the `figma/` module with generated `data.rs` (~4.9k lines
of Figma palette data).

## Commands

```bash
cargo test -p open-colors-core
cargo clippy -p open-colors-core --all-targets -- -D warnings
cargo fmt -p open-colors-core -- --check
```

## Conventions

- Lib name is `color`; package name carries the `colors-` prefix — preserve both.
- Colour math lives here only; the CLI formats and dispatches.
- Deterministic output: palette/random commands accept a `--seed`; the same
  seed must produce the same colours on every platform.
- `figma/data.rs` is generated — regenerate via the documented pipeline, do
  not hand-edit.
- Errors are `Result<_, String>`; keep the crate lean, one responsibility.

## Validation

`cargo test -p open-colors-core`; coverage gate `make coverage` (≥80% lines/functions).

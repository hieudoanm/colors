# Architecture — colors

## Crates

```
colors-core (lib `color`)          colors-cli (`colors` binary)
  parsing · conversions              clap args · --json/--swatch
  RGB/HSL/HCL/OKLCH/CMYK            exit codes · IO
  luminance/contrast
  palette generation
  bundled Figma data
        ▲                                ▲
        └──────── colors-wasm ────────────┘
                  #[wasm_bindgen] facade → pkg/ → @colors/wasm
                        ▲
              packages/landing /app/<slug> tools (client-side)
```

- **`colors-core` is pure:** no I/O, no clap — every surface (CLI, WASM,
  extensions) calls the same functions, so results can't diverge.
- **CLI owns presentation:** `--json`/`--swatch` formatting lives in
  `colors-cli`, not the core.
- **WASM is a facade:** `colors-wasm` only marshals types across the
  boundary; `wasm-pack build` output is consumed as `@colors/wasm`.

## Key decisions

- **Single static binary:** musl/static-friendly release builds, zero
  runtime deps — install is `curl | sh`.
- **Bundled Figma data:** palette tables compile into the binary —
  lookups work fully offline.
- **Seeded randomness:** `--seed` makes `random` reproducible for tests
  and scripting.
- **JSON-first:** every command supports `--json` so the CLI composes in
  pipelines.

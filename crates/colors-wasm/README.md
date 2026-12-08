# colors-wasm

`wasm-bindgen` exports of `colors-core` conversions for browser use
(`wasm32-unknown-unknown`). Also a pnpm workspace package (`@colors/wasm`)
whose generated `pkg/` is consumed by the landing `/app/` tools and the VS
Code extension (`wasm/` via `scripts/ensure-wasm.mjs`).

## Purpose

WebAssembly bindings for the colors color engine — enables browser-based
color conversion and palette generation through the landing page tools and
editor extensions.

## Conventions

- Exports return `JsValue` strings holding serialized JSON — consumers
  `JSON.parse` them (`parseWasm` in the landing, `wasm.ts` in VS Code).
  Do not reintroduce `serde-wasm-bindgen` for `Value` payloads: it
  serializes objects as JS `Map`s on the nodejs target.
- Keep the public surface thin — all colour math stays in `colors-core`.

## Commands

```bash
make build-wasm    # wasm-pack build -> pkg/ (gitignored)
pnpm --filter @colors/wasm run build:wasm
cargo build -p colors-wasm --target wasm32-unknown-unknown
cargo clippy -p colors-wasm --all-targets -- -D warnings
cargo fmt -p colors-wasm -- --check
```

## Validation

`cargo build -p colors-wasm --target wasm32-unknown-unknown`; landing
`pnpm --filter colors-landing build` exercises `pkg/`.

See [`AGENTS.md`](AGENTS.md) for the full implementation contract.

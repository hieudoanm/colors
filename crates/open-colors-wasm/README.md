# open-colors-wasm

`wasm-bindgen` exports of `open-colors-core` conversions for browser use
(`wasm32-unknown-unknown`). Also a pnpm workspace package (`@open.colors/wasm`)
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
- Keep the public surface thin — all colour math stays in `open-colors-core`.

## Commands

```bash
make build-wasm    # wasm-pack build -> pkg/ (gitignored)
pnpm --filter @open.colors/wasm run build:wasm
cargo build -p open-colors-wasm --target wasm32-unknown-unknown
cargo clippy -p open-colors-wasm --all-targets -- -D warnings
cargo fmt -p open-colors-wasm -- --check
```

## Validation

`cargo build -p open-colors-wasm --target wasm32-unknown-unknown`; landing
`pnpm --filter @open.colors/landing build` exercises `pkg/`.

See [`AGENTS.md`](AGENTS.md) for the full implementation contract.

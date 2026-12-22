# AGENTS.md — crates/open-colors-wasm (`@open.colors/wasm`)

`wasm-bindgen` exports of `open-colors-core` conversions for browser use
(`wasm32-unknown-unknown`). Also a pnpm workspace package (`@open.colors/wasm`)
whose generated `pkg/` is consumed by the landing `/app/` tools and the VS
Code extension (`wasm/` via `scripts/ensure-wasm.mjs`).

## Commands

```bash
make build-wasm    # wasm-pack build -> pkg/ (gitignored)
pnpm --filter @open.colors/wasm run build:wasm
```

## Conventions

- Exports return `JsValue` strings holding serialized JSON — consumers
  `JSON.parse` them (`parseWasm` in the landing, `wasm.ts` in VS Code).
  Do not reintroduce `serde-wasm-bindgen` for `Value` payloads: it
  serializes objects as JS `Map`s on the nodejs target.
- Keep the public surface thin — all colour math stays in `open-colors-core`.

## Validation

`cargo build -p open-colors-wasm --target wasm32-unknown-unknown`; landing
`pnpm --filter @open.colors/landing build` exercises `pkg/`.

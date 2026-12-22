# AGENTS.md — packages/extensions/editors/vscode

VS Code extension (`open-colors-vscode`, publisher `hieudoanm`) that highlights,
picks and converts colour literals using the repo's own `open-colors-core`
engine compiled to WebAssembly.

## Structure

- `wasm/` — generated `wasm-bindgen --target nodejs` output of
  `crates/open-colors-wasm` (gitignored; `scripts/ensure-wasm.mjs` builds it via
  `make -C crates/open-colors-wasm build-wasm-node` when missing). All colour
  math goes through this module — never reimplement parsing/conversion in
  TypeScript.
- `src/wasm.ts` — loads `wasm/open_colors_wasm.js` (self-initialising CJS) and
  wraps the JSON-string API into typed helpers.
- `src/scan.ts` — pure-ish scanner: regex candidates → `convert()` filter.
  Inject the convert fn in tests.
- `src/highlight.ts` — background decorations, one `TextEditorDecorationType`
  per unique colour (cached, disposed when unused), refreshed on
  editor/selection/text/config change (150 ms debounce).
- `src/providers.ts` — `DocumentColorProvider` (native decorators + format
  `ColorPresentation`s) and `HoverProvider` (conversion table).
- `src/commands.ts` — `open-colors.convert` and `open-colors.copyValue`
  commands.
- `src/extension.ts` — activation wiring only.

## Commands

```bash
pnpm --filter open-colors-vscode typecheck
pnpm --filter open-colors-vscode lint
pnpm --filter open-colors-vscode test
pnpm --filter open-colors-vscode build
pnpm --filter open-colors-vscode package
```

## Conventions

- `package.json` is public API: command IDs (`open-colors.convert`,
  `open-colors.copyValue`), configuration keys (`open-colors.highlight.enabled`,
  `open-colors.hover.enabled`) and `engines.vscode` must stay in sync with
  `src/`.
- The wasm API returns JSON **strings** (or `null`) — always parse through
  `src/wasm.ts`, never call the raw module elsewhere.
- Recognised notation is exactly what `open-colors-core` parses: comma-separated
  `#hex`/`rgb()`/`hsl()`/`hcl()`/`oklch()`/`cmyk()`. Do not extend the regex
  beyond what the engine accepts.
- Follow the repo-level AGENTS.md and the mars extension rules: strict TS, no
  `any`, arrow-function style (`func-style` lint), dispose every registration,
  keep files ≤200 lines where practical.
- Tests: vitest, node environment — the nodejs-target wasm loads natively.
- `.vscodeignore` keeps `src/`, tests and configs out of the vsix; `wasm/` and
  `out/` must stay included.

## Validation

Same commands as above must pass; the vsix must include `wasm/` and `out/`.

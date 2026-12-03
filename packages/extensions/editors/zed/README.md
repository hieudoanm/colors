# colors — Zed extension

Colour conversion and palette generation in Zed via the `colors` CLI.

## Features

- **`/colors <args>`** — pass any `colors` CLI arguments straight through:
  - `/colors convert #be185d` — every colour space
  - `/colors palette "#be185d" -s analogous -n 5`
  - `/colors random 5`, `/colors figma hex #be185d`, …

## Requirements

- The `colors` CLI on `PATH`, or a release binary is auto-downloaded from
  the matching `cli-colors-*` GitHub release asset.

The extension is a Rust `cdylib` compiled to `wasm32-wasip2` — it contains
no colour math, it shells out to the CLI (same approach as the JetBrains
plugin).

## Build & package

```bash
make build      # cargo build --release --target wasm32-wasip2
make package    # → download/extension-zed-colors.tar.gz
make lint format
```

## Install

From a Zed extension archive: `zed: install extension` pointing at
`download/extension-zed-colors.tar.gz`, or via the Zed extensions UI.

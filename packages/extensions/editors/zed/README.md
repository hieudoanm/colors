# open.colors — Zed extension

Colour conversion and palette generation in Zed via the `open-colors` CLI.

## Features

- **`/open-open-colors <args>`** — pass any `open-colors` CLI arguments straight through:
  - `/open-colors convert #be185d` — every colour space
  - `/open-colors palette "#be185d" -s analogous -n 5`
  - `/open-colors random 5`, `/open-colors figma hex #be185d`, …

## Requirements

- The `open-colors` CLI on `PATH`, or a release binary is auto-downloaded from
  the matching `cli-open-colors-*` GitHub release asset.

The extension is a Rust `cdylib` compiled to `wasm32-wasip2` — it contains
no colour math, it shells out to the CLI (same approach as the JetBrains
plugin).

## Build & package

```bash
make build      # cargo build --release --target wasm32-wasip2
make package    # → download/extension-zed-open-colors.tar.gz
make lint format
```

## Install

From a Zed extension archive: `zed: install extension` pointing at
`download/extension-zed-open-colors.tar.gz`, or via the Zed extensions UI.

# 09 — Testing Strategy

- **Unit/integration** — `cargo test --workspace` over `open-colors-core`
  conversions/palettes and CLI parsing/formatting.
- **Coverage gate** — `cargo llvm-cov --fail-under-lines 80
--fail-under-functions 80` for new/changed code.
- **WASM boundary** — exercised through landing `/app` tools; rebuild
  `open-colors-wasm/pkg` before landing checks after core changes.
- **Acceptance:** `make build|test|coverage|clippy|fmt` clean; every CLI
  command's `--json` output is stable and parseable.

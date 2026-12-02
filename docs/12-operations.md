# 12 — Operations

See [`operations.md`](operations.md) for the runbook.

- **Offline guarantee:** no command may add network calls — Figma data is
  bundled in `colors-core`; keep it that way.
- **WASM drift:** after changing `colors-core`/`colors-wasm`, rebuild
  `pkg/` before building the landing site or `/app` tools will use stale
  math.
- **Release naming:** binaries are `cli-colors-<target>`; `install.sh` and
  CI release jobs must agree on names.
- **Rollback:** releases are immutable artifacts; republish `latest` or
  pin a version.

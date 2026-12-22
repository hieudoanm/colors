# 12 — Operations

- **Offline guarantee:** no command may add network calls — Figma data is
  bundled in `open-colors-core`; keep it that way.
- **WASM drift:** after changing `open-colors-core`/`open-colors-wasm`, rebuild
  `pkg/` before building the landing site or `/app` tools will use stale
  math.
- **Release naming:** binaries are `cli-open-colors-<target>`; `install.sh` and
  CI release jobs must agree on names.
- **Rollback:** releases are immutable artifacts; republish `latest` or
  pin a version.

---

## Build & test

```bash
cargo build --release        # prints binary size
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all -- --check
make build|test|coverage|clippy|fmt|run|install|clean
```

JS side:

```bash
pnpm install
pnpm --filter @open.colors/wasm run build:wasm   # regenerate pkg/ after core changes
pnpm --filter @open.colors/landing dev|lint|typecheck|build
```

## Release

CI builds static binaries per target, publishes the rolling `latest`
GitHub release, and deploys the landing site. `install.sh` resolves
`latest` (or a tag) with a cargo-source fallback.

## Debugging

- Conversion bugs: reduce to a single model pair; `open-colors-core` is pure —
  unit-test the function directly.
- `/app` tool bugs: confirm `open-colors-wasm/pkg` was rebuilt after the last
  `open-colors-core` change.
- Palette/Figma issues: data is bundled — check the dataset tables in
  `open-colors-core`, not the network.

## Security

Fully offline; no telemetry, no network egress anywhere in the pipeline.

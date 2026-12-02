# Operations — colors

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
pnpm --filter @colors/wasm run build:wasm   # regenerate pkg/ after core changes
pnpm --filter colors-landing dev|lint|typecheck|build
```

## Release

CI builds static binaries per target, publishes the rolling `latest`
GitHub release, and deploys the landing site. `install.sh` resolves
`latest` (or a tag) with a cargo-source fallback.

## Debugging

- Conversion bugs: reduce to a single model pair; `colors-core` is pure —
  unit-test the function directly.
- `/app` tool bugs: confirm `colors-wasm/pkg` was rebuilt after the last
  `colors-core` change.
- Palette/Figma issues: data is bundled — check the dataset tables in
  `colors-core`, not the network.

## Security

Fully offline; no telemetry, no network egress anywhere in the pipeline.

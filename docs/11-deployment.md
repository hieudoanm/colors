# 11 — Deployment

- **CLI:** prebuilt static binaries on GitHub Releases
  (`macos-arm64`, `macos-amd64`, `linux-x86_64`); `scripts/install.sh`
  fetches them (cargo fallback), `install-local.sh` builds from source;
  both install to `~/.local/bin` (`INSTALL_DIR` override).
- **WASM:** `pnpm --filter @open.colors/wasm run build:wasm` regenerates
  `crates/open-colors-wasm/pkg` (gitignored) — required before landing builds.
- **Landing:** `packages/landing` static export → GitHub Pages at
  `/open.colors` via CI.
- **CI:** `make` targets + GitHub Actions publish the rolling `latest`
  release and deploy Pages on `master`.

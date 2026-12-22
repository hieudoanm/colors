#!/usr/bin/env bash
#
# install-local.sh — Build (if needed) and install open-colors from this checkout.
#
# Unlike install.sh (which downloads a prebuilt release), this script always
# installs the binary produced by the local working tree, making it suitable
# for development and testing local changes.
#
# Usage:
#   ./scripts/install-local.sh                     # CLI (default)
#   ./scripts/install-local.sh --vscode            # VS Code extension
#   ./scripts/install-local.sh --zed               # Zed extension
#   ./scripts/install-local.sh --jetbrains         # JetBrains plugin
#   INSTALL_DIR=/usr/local/bin ./scripts/install-local.sh
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

VSCODE_DIR="$REPO_ROOT/packages/extensions/editors/vscode"
ZED_DIR="$REPO_ROOT/packages/extensions/editors/zed"
JETBRAINS_DIR="$REPO_ROOT/packages/extensions/editors/jetbrains"

BINARY="$REPO_ROOT/target/release/open-colors"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

usage() {
  cat <<'EOF'
Usage: install-local.sh [--cli|--vscode|--zed|--jetbrains] [DEST]

  --cli        Build the open-colors binary and install into INSTALL_DIR
               (default; INSTALL_DIR defaults to ~/.local/bin)
  --vscode     Build the VS Code extension and install
               vsix/open-colors-vscode.vsix via the 'code' CLI
  --zed        Build the Zed extension (wasm32-wasip2) and unpack the
               tarball into DEST/open-colors-zed (default ~/Downloads)
  --jetbrains  Build the JetBrains plugin zip (./gradlew buildPlugin)

DEST is the download directory for --vscode and --jetbrains
(default ~/Downloads); ignored for --cli and --zed.
EOF
  exit "${1:-0}"
}

MODE=cli
DEST=""
for arg in "$@"; do
  case "$arg" in
    --cli)        MODE=cli ;;
    --vscode)     MODE=vscode ;;
    --zed)        MODE=zed ;;
    --jetbrains)  MODE=jetbrains ;;
    -h|--help)    usage 0 ;;
    --*)          die "Unknown flag: $arg" ;;
    *)            [ -z "$DEST" ] && DEST="$arg" || die "Unexpected argument: $arg" ;;
  esac
done

# --- VS Code (.vsix) --------------------------------------------------------
install_vscode() {
  command -v pnpm >/dev/null 2>&1 || die "pnpm not found; install pnpm 12+"
  log "Building VS Code extension (wasm + vsix)"
  # ensure-wasm.mjs only builds wasm/ when missing — wipe it (plus the tsc
  # output and previous vsix) so the package is always fresh.
  rm -rf "$VSCODE_DIR/out" "$VSCODE_DIR/wasm" "$VSCODE_DIR/vsix"
  (cd "$VSCODE_DIR" && pnpm package)
  local vsix="$VSCODE_DIR/vsix/open-colors-vscode.vsix"
  [ -f "$vsix" ] || die "Expected $vsix after pnpm package"

  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/Downloads"
  mkdir -p "$dir"

  if command -v code >/dev/null 2>&1; then
    log "Installing extension: code --install-extension $vsix"
    if code --install-extension "$vsix"; then
      log "Installed open-colors-vscode"
    else
      log "code --install-extension failed; copied $dir/open-colors-vscode.vsix"
      cp "$vsix" "$dir/open-colors-vscode.vsix"
    fi
  else
    cp "$vsix" "$dir/open-colors-vscode.vsix"
    log "Copied $dir/open-colors-vscode.vsix"
    cat <<EOF

Next steps (VS Code):
  The 'code' CLI was not found. Install the extension manually:
  1. Open VS Code → Extensions view (Cmd+Shift+X)
  2. Click "…" → "Install from VSIX…"
  3. Pick: $dir/open-colors-vscode.vsix
EOF
  fi
}

# --- Zed (tarball — shells out to the open-colors CLI) ----------------------------
install_zed() {
  command -v cargo >/dev/null 2>&1 || die "cargo not found; install Rust from https://rustup.rs"
  command -v make >/dev/null 2>&1 || die "make not found"
  rustup target list --installed | grep -q wasm32-wasip2 \
    || die "wasm32-wasip2 target missing; run: rustup target add wasm32-wasip2"
  log "Building Zed extension (wasm32-wasip2 + tarball)"
  # zed is a workspace member — its wasm lands in the shared target dir.
  rm -rf "$REPO_ROOT/target/wasm32-wasip2"
  (cd "$ZED_DIR" && make package)
  local tarball="$ZED_DIR/download/extension-zed-open-colors.tar.gz"
  [ -f "$tarball" ] || die "Expected $tarball after make package"

  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/Downloads"
  mkdir -p "$dir/open-colors-zed"
  tar -xzf "$tarball" -C "$dir/open-colors-zed"
  log "Unpacked Zed extension to $dir/open-colors-zed"
  cat <<EOF

Next steps (Zed):
  1. Open the command palette → "zed: install extension"
  2. Choose "Install Dev Extension"
  3. Select: $dir/open-colors-zed
  The extension shells out to the 'open-colors' CLI (or downloads the matching
  release binary). Install it too: ./scripts/install-local.sh
  Then use /open-open-colors <args> in the assistant panel.
EOF
}

# --- JetBrains (plugin zip) ---------------------------------------------------
install_jetbrains() {
  command -v java >/dev/null 2>&1 || die "java not found; install JDK 21+"
  log "Building JetBrains plugin (./gradlew buildPlugin)"
  rm -rf "$JETBRAINS_DIR/build"
  (cd "$JETBRAINS_DIR" && ./gradlew buildPlugin --console=plain)
  local zip
  zip="$(find "$JETBRAINS_DIR/build/distributions" -name '*.zip' | head -1)"
  [ -f "$zip" ] || die "Expected a plugin zip under $JETBRAINS_DIR/build/distributions"

  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/Downloads"
  mkdir -p "$dir"
  cp "$zip" "$dir/extension-jetbrains-open-colors.zip"
  log "Copied $dir/extension-jetbrains-open-colors.zip"
  cat <<EOF

Next steps (JetBrains):
  1. Open Settings → Plugins → ⚙ → "Install Plugin from Disk…"
  2. Pick: $dir/extension-jetbrains-open-colors.zip
  The plugin shells out to the 'open-colors' CLI — install it too
  (./scripts/install-local.sh) or set the path in Settings → Tools → open-colors.
EOF
}

# --- CLI ---------------------------------------------------------------------
install_cli() {
# --- Detect platform ---------------------------------------------------------
OS="$(uname -s)"
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64 | amd64) ARCH="x86_64" ;;
    arm64 | aarch64) ARCH="aarch64" ;;
esac
OS_LOWER="$(echo "$OS" | tr '[:upper:]' '[:lower:]')"
echo "Detected platform: ${OS_LOWER}-${ARCH}"

case "$OS_LOWER" in
    darwin | linux) ;;
    *)
        echo "warning: untested platform '${OS}'; continuing anyway" >&2
        ;;
esac

# --- Ensure a fresh release build exists -------------------------------------
needs_build=0
if [[ ! -x "$BINARY" ]]; then
    needs_build=1
    echo "No release build found at target/release/open-colors"
elif [[ Cargo.toml -nt "$BINARY" || Cargo.lock -nt "$BINARY" ]] \
    || [[ -n "$(find crates -type f -name '*.rs' -newer "$BINARY" -print -quit 2>/dev/null)" ]]; then
    needs_build=1
    echo "Release build is stale (sources changed since last build)"
fi

if [[ "$needs_build" -eq 1 ]]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo "error: cargo not found; install the Rust toolchain from https://rustup.rs" >&2
        exit 1
    fi
    echo "Building release binary (this may take a while)..."
    cargo build --release
fi

if [[ ! -x "$BINARY" ]]; then
    echo "error: build finished but $BINARY is missing" >&2
    exit 1
fi

# --- Install (always overwrite: force fresh install) --------------------------
mkdir -p "$INSTALL_DIR"
install -m 0755 "$BINARY" "$INSTALL_DIR/open-colors"
echo "Installed colors to $INSTALL_DIR/open-colors"

# A different `open-colors` earlier on PATH would shadow this install. Warn
# instead of silently installing a binary the user cannot reach.
if command -v open-colors >/dev/null 2>&1; then
    resolved="$(command -v open-colors)"
    if [[ "$resolved" != "$INSTALL_DIR/open-colors" ]]; then
        echo "warning: \`colors\` currently resolves to $resolved, not $INSTALL_DIR/open-colors" >&2
        echo "         reinstall with a directory earlier on PATH, e.g.:" >&2
        echo "           INSTALL_DIR=\$HOME/bin ./scripts/install-local.sh" >&2
    fi
else
    case ":$PATH:" in
        *":$INSTALL_DIR:"*) ;;
        *)
            echo "warning: $INSTALL_DIR is not on PATH; add it or invoke $INSTALL_DIR/open-colors directly" >&2
            ;;
    esac
fi

"$INSTALL_DIR/open-colors" --version || true
}

case "$MODE" in
  cli)        install_cli ;;
  vscode)     install_vscode ;;
  zed)        install_zed ;;
  jetbrains)  install_jetbrains ;;
esac

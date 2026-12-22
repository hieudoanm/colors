#!/usr/bin/env bash
set -euo pipefail

REPO="hieudoanm/open.colors"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

echo "Installing open-colors..."

# Try to download prebuilt binary if available
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64 | amd64) ARCH="x86_64" ;;
  arm64 | aarch64) ARCH="aarch64" ;;
esac

case "$OS" in
  linux)  TRIPLE="${ARCH}-unknown-linux-gnu" ;;
  darwin) TRIPLE="${ARCH}-apple-darwin" ;;
  *)      TRIPLE="${ARCH}-pc-windows-msvc" ;;
esac

BINARY_URL="https://github.com/${REPO}/releases/latest/download/cli-open-colors-${TRIPLE}"
[[ "$OS" != "linux" && "$OS" != "darwin" ]] && BINARY_URL="${BINARY_URL}.exe"
TMP_BIN="$(mktemp -t open-colors.XXXXXX)"
trap 'rm -f "$TMP_BIN"' EXIT

if command -v curl >/dev/null 2>&1; then
  if curl -fsSL --connect-timeout 15 --retry 3 -o "$TMP_BIN" "$BINARY_URL" 2>/dev/null \
      && [ -s "$TMP_BIN" ]; then
    chmod +x "$TMP_BIN"
    mkdir -p "$INSTALL_DIR"
    install -m 0755 "$TMP_BIN" "$INSTALL_DIR/open-colors" 2>/dev/null \
      || mv "$TMP_BIN" "$INSTALL_DIR/open-colors"
    echo "open-colors installed to $INSTALL_DIR/open-colors"
    "$INSTALL_DIR/open-colors" --version || true
    exit 0
  fi
fi

# Fallback: build from source with cargo
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust toolchain not found. Please install Rust from https://rustup.rs"
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR" "$TMP_BIN"' EXIT
cd "$TMP_DIR"
git clone --depth 1 "https://github.com/${REPO}.git" open.colors
cd open.colors
cargo build --release
mkdir -p "$INSTALL_DIR"
install -m 0755 target/release/open-colors "$INSTALL_DIR/open-colors"
echo "open-colors installed to $INSTALL_DIR/open-colors"
"$INSTALL_DIR/open-colors" --version || true

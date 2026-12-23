#!/usr/bin/env bash
set -euo pipefail

MODE="cli"
for arg in "$@"; do
  case "$arg" in
    --desktop) MODE="desktop" ;;
    -h|--help)
      cat <<'EOF'
Usage: install.sh [--cli|--desktop]

  --cli       Install the open-colors CLI (default)
  --desktop   Install Colors Vision (camera colour meter): macOS gets the
              .app bundle, Linux/Windows get the binary (downloaded from
              the latest release, or built from source as a fallback)
EOF
      exit 0 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

REPO="hieudoanm/open.colors"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

# --- Desktop app (Colors Vision) ------------------------------------------------
desktop_arch() { # prints aarch64|x86_64 for the release asset names
  case "$(uname -m)" in
    arm64|aarch64) echo "aarch64" ;;
    x86_64|amd64)  echo "x86_64" ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
}

desktop_download() { # $1 asset name, $2 output path
  local url="https://github.com/${REPO}/releases/latest/download/$1"
  command -v curl >/dev/null 2>&1 \
    && curl -fsSL --connect-timeout 15 --retry 3 -o "$2" "$url" 2>/dev/null \
    && [ -s "$2" ]
}

desktop_install_binary() { # $1 asset name, $2 binary name in INSTALL_DIR
  local asset="$1" name="$2" tmp bin
  tmp="$(mktemp -d)"
  bin="$tmp/$asset"
  if desktop_download "$asset" "$bin"; then
    chmod +x "$bin" 2>/dev/null || true
    mkdir -p "$INSTALL_DIR"
    install -m 0755 "$bin" "$INSTALL_DIR/$name" 2>/dev/null \
      || cp "$bin" "$INSTALL_DIR/$name"
    rm -rf "$tmp"
    echo "Colors Vision installed to $INSTALL_DIR/$name"
    echo "Make sure $INSTALL_DIR is on your PATH."
    exit 0
  fi
  rm -rf "$tmp"
  desktop_build_from_source "$name"
}

desktop_build_from_source() { # $1 binary name to install
  command -v cargo >/dev/null 2>&1 || {
    echo "No prebuilt desktop release found and cargo is not installed."
    echo "Install Rust from https://rustup.rs, then re-run:" >&2
    echo "  ./scripts/install-local.sh --desktop" >&2
    exit 1
  }
  local src_dir bin
  src_dir="$(mktemp -d)/open.colors"
  echo "Building Colors Vision from source (this can take a while)..."
  git clone --depth 1 "https://github.com/${REPO}.git" "$src_dir"
  (cd "$src_dir" && cargo build --release -p colors-vision)
  bin="$src_dir/target/release/colors-vision"
  [ -f "$bin.exe" ] && bin="$bin.exe"
  [ -f "$bin" ] || { echo "build did not produce $bin" >&2; exit 1; }
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$bin" "$INSTALL_DIR/$1" 2>/dev/null || cp "$bin" "$INSTALL_DIR/$1"
  echo "Colors Vision installed to $INSTALL_DIR/$1"
  echo "Make sure $INSTALL_DIR is on your PATH."
}

install_desktop() {
  local os arch
  os="$(uname -s)"
  arch="$(desktop_arch)"

  case "$os" in
    Darwin)
      # Prefer the .app bundle DMG (arm64 + x86_64) into /Applications.
      local tmp dmg mnt url app
      tmp="$(mktemp -d)"
      dmg="$tmp/desktop-colors-vision-macos.dmg"
      mnt="$tmp/mnt"
      url="https://github.com/${REPO}/releases/latest/download/desktop-colors-vision-macos.dmg"
      if command -v hdiutil >/dev/null 2>&1 \
          && desktop_download "desktop-colors-vision-macos.dmg" "$dmg" \
          && hdiutil attach "$dmg" -mountpoint "$mnt" -nobrowse -quiet 2>/dev/null \
          && [ -d "$mnt/$(uname -m)/Colors Vision.app" ]; then
        app="$mnt/$(uname -m)/Colors Vision.app"
        local dest="/Applications"
        [ -w "$dest" ] || { dest="$HOME/Applications"; mkdir -p "$dest"; }
        rm -rf "$dest/Colors Vision.app"
        cp -R "$app" "$dest/Colors Vision.app"
        hdiutil detach "$mnt" -quiet
        xattr -dr com.apple.quarantine "$dest/Colors Vision.app" 2>/dev/null || true
        rm -rf "$tmp"
        echo "Colors Vision installed to $dest/Colors Vision.app"
        echo "First launch: right-click → Open (ad-hoc signed build)."
        exit 0
      fi
      hdiutil detach "$mnt" -quiet 2>/dev/null || true
      rm -rf "$tmp"
      # Fall back to the raw CLI-style binary, then to a source build.
      desktop_install_binary \
        "desktop-colors-vision-${arch}-apple-darwin" "colors-vision"
      ;;
    Linux)
      desktop_install_binary \
        "desktop-colors-vision-${arch}-unknown-linux-gnu" "colors-vision"
      ;;
    MINGW*|MSYS*|CYGWIN*|Windows*)
      [ "$arch" = "x86_64" ] || {
        echo "Windows desktop builds are x86_64 only (got $arch)" >&2; exit 1; }
      desktop_install_binary \
        "desktop-colors-vision-x86_64-pc-windows-msvc.exe" "colors-vision.exe"
      ;;
    *)
      echo "--desktop supports macOS, Linux and Windows (got $os)" >&2
      exit 1 ;;
  esac
}

if [ "$MODE" = "desktop" ]; then
  install_desktop
  exit 0
fi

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

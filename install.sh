#!/usr/bin/env sh
set -eu

REPO="KPV2004/adlc-loop"
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
SKILL_DIR="${SKILL_DIR:-$HOME/.config/skillshare/skills/adlc-loop}"
SKIP_UI_JOURNEY=0
VERSION="latest"
FORCE=0
BUILD_FROM_SOURCE=0

usage() {
  cat <<EOF
Install adlc-gate (Rust CLI) and the adlc-loop skill.

Usage:
  ./install.sh [options]

Options:
  --bin-dir DIR     Where to install adlc-gate (default: ~/.local/bin)
  --skill-dir DIR   Where to install adlc-loop skill (default: ~/.config/skillshare/skills/adlc-loop)
  --skip-ui-journey Do not install the bundled ui-journey-review skill alongside adlc-loop
  --version TAG     Release tag to download (default: latest)
  --from-source     Build adlc-gate locally with cargo instead of downloading a release binary
  --force           Overwrite existing adlc-loop skill directory without aborting
  -h, --help        Show this help message
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --bin-dir)
      shift
      [ $# -gt 0 ] || { echo "error: missing value for --bin-dir" >&2; exit 2; }
      BIN_DIR="$1"
      ;;
    --skill-dir)
      shift
      [ $# -gt 0 ] || { echo "error: missing value for --skill-dir" >&2; exit 2; }
      SKILL_DIR="$1"
      ;;
    --skip-ui-journey)
      SKIP_UI_JOURNEY=1
      ;;
    --version)
      shift
      [ $# -gt 0 ] || { echo "error: missing value for --version" >&2; exit 2; }
      VERSION="$1"
      ;;
    --from-source)
      BUILD_FROM_SOURCE=1
      ;;
    --force)
      FORCE=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
  shift
done

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"
  case "$os:$arch" in
    Darwin:arm64) echo "aarch64-apple-darwin" ;;
    Darwin:x86_64) echo "x86_64-apple-darwin" ;;
    Linux:x86_64) echo "x86_64-unknown-linux-gnu" ;;
    *) echo "" ;;
  esac
}

install_binary() {
  mkdir -p "$BIN_DIR"
  script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"

  if [ "$BUILD_FROM_SOURCE" -eq 1 ]; then
    echo "Building adlc-gate from source..."
    if [ ! -f "$script_dir/Cargo.toml" ]; then
      echo "error: Cargo.toml not found next to install.sh; clone the repo first." >&2
      exit 1
    fi
    (cd "$script_dir" && cargo build --release)
    cp "$script_dir/target/release/adlc-gate" "$BIN_DIR/adlc-gate"
    chmod +x "$BIN_DIR/adlc-gate"
    return
  fi

  target="$(detect_target)"
  if [ -n "$target" ] && command -v curl >/dev/null 2>&1; then
    if [ "$VERSION" = "latest" ]; then
      url="https://github.com/${REPO}/releases/latest/download/adlc-gate-${target}.tar.gz"
    else
      url="https://github.com/${REPO}/releases/download/${VERSION}/adlc-gate-${target}.tar.gz"
    fi
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading ${url}..."
    if curl -fsSL "$url" -o "$tmp/adlc-gate.tar.gz"; then
      tar -xzf "$tmp/adlc-gate.tar.gz" -C "$tmp"
      cp "$tmp/adlc-gate" "$BIN_DIR/adlc-gate"
      chmod +x "$BIN_DIR/adlc-gate"
      rm -rf "$tmp"
      trap - EXIT
      return
    fi
    rm -rf "$tmp"
    trap - EXIT
    echo "Release download unavailable; falling back to local cargo build..."
  fi

  if [ -f "$script_dir/Cargo.toml" ] && command -v cargo >/dev/null 2>&1; then
    (cd "$script_dir" && cargo build --release)
    cp "$script_dir/target/release/adlc-gate" "$BIN_DIR/adlc-gate"
    chmod +x "$BIN_DIR/adlc-gate"
    return
  fi

  echo "error: could not download prebuilt binary and local cargo build is unavailable." >&2
  echo "Install Rust (https://rustup.rs) and run: cargo install --git https://github.com/${REPO}.git" >&2
  exit 1
}

install_skill() {
  script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
  src_skill="$script_dir/skill/adlc-loop"

  if [ -e "$SKILL_DIR" ] && [ "$FORCE" -ne 1 ]; then
    echo "error: $SKILL_DIR already exists. Re-run with --force to overwrite." >&2
    exit 1
  fi

  parent_dir="$(dirname -- "$SKILL_DIR")"
  mkdir -p "$parent_dir"

  if [ -d "$src_skill" ]; then
    rm -rf "$SKILL_DIR"
    cp -R "$src_skill" "$SKILL_DIR"
    return
  fi

  if command -v curl >/dev/null 2>&1 && command -v tar >/dev/null 2>&1; then
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    ref="main"
    if [ "$VERSION" != "latest" ]; then
      ref="$VERSION"
    fi
    url="https://github.com/${REPO}/archive/${ref}.tar.gz"
    echo "Downloading skill files from ${url}..."
    curl -fsSL "$url" -o "$tmp/repo.tar.gz"
    tar -xzf "$tmp/repo.tar.gz" -C "$tmp"
    extracted="$(find "$tmp" -maxdepth 3 -type d -name adlc-loop | head -n 1)"
    if [ -z "$extracted" ]; then
      echo "error: skill/adlc-loop not found in archive." >&2
      exit 1
    fi
    rm -rf "$SKILL_DIR"
    cp -R "$extracted" "$SKILL_DIR"
    rm -rf "$tmp"
    trap - EXIT
    return
  fi

  echo "error: could not locate skill/adlc-loop." >&2
  exit 1
}

install_ui_journey() {
  if [ "$SKIP_UI_JOURNEY" -eq 1 ]; then
    return
  fi

  script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
  parent_dir="$(dirname -- "$SKILL_DIR")"
  dest_ui="$parent_dir/ui-journey-review"
  src_ui="$script_dir/skill/ui-journey-review"

  if [ -e "$dest_ui" ] && [ "$FORCE" -ne 1 ]; then
    echo "Keeping existing ui-journey-review at $dest_ui (use --force to overwrite)."
    return
  fi

  mkdir -p "$parent_dir"

  if [ -d "$src_ui" ]; then
    rm -rf "$dest_ui"
    cp -R "$src_ui" "$dest_ui"
    return
  fi

  if command -v curl >/dev/null 2>&1 && command -v tar >/dev/null 2>&1; then
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    ref="main"
    if [ "$VERSION" != "latest" ]; then
      ref="$VERSION"
    fi
    url="https://github.com/${REPO}/archive/${ref}.tar.gz"
    curl -fsSL "$url" -o "$tmp/repo.tar.gz"
    tar -xzf "$tmp/repo.tar.gz" -C "$tmp"
    extracted="$(find "$tmp" -maxdepth 3 -type d -name ui-journey-review | head -n 1)"
    if [ -n "$extracted" ]; then
      rm -rf "$dest_ui"
      cp -R "$extracted" "$dest_ui"
    fi
    rm -rf "$tmp"
    trap - EXIT
  fi
}

install_binary
install_skill
install_ui_journey

echo ""
echo "Installed:"
echo "  binary: $BIN_DIR/adlc-gate"
echo "  skill:  $SKILL_DIR"
if [ "$SKIP_UI_JOURNEY" -ne 1 ]; then
  echo "  ux/ui:  $(dirname -- "$SKILL_DIR")/ui-journey-review"
fi
echo ""
echo "Next steps:"
echo "  1. Ensure $BIN_DIR is on your PATH"
echo "  2. Run: adlc-gate doctor"
echo "  3. If you use skillshare: skillshare sync"

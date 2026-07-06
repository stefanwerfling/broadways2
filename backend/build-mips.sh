#!/usr/bin/env bash
# Cross-compile for the PCTV Broadway (MIPS32r2 little-endian, musl-static).
#
# One-time prerequisites:
#   1. rustup toolchain install nightly --component rust-src
#   2. Install musl-cross-make (see backend/README.md → Cross-compile).
#      Result: mipsel-linux-musl-gcc must be on PATH.
#
# Usage: ./build-mips.sh [release|debug]

set -euo pipefail
cd "$(dirname "$0")"

MODE="${1:-release}"
TARGET="mipsel-unknown-linux-musl"

if ! command -v mipsel-linux-musl-gcc >/dev/null; then
  echo "MISSING: mipsel-linux-musl-gcc not on PATH."
  echo "Setup: see backend/README.md"
  exit 1
fi

if ! rustup toolchain list | grep -q '^nightly'; then
  echo "MISSING: nightly toolchain. Install with:"
  echo "  rustup toolchain install nightly --component rust-src"
  exit 1
fi

# mipsel-unknown-linux-musl is Tier 3 → -Zbuild-std required (see .cargo/config.toml).
case "$MODE" in
  release) cargo +nightly build --release --target "$TARGET" ;;
  debug)   cargo +nightly build           --target "$TARGET" ;;
  *) echo "usage: $0 [release|debug]"; exit 2 ;;
esac

BIN="target/${TARGET}/${MODE}/broadwayd"
if [[ ! -f "$BIN" ]]; then
  echo "binary missing: $BIN"; exit 3
fi

# strip: musl-cross ships its own strip; Rust already sets strip="symbols".
mipsel-linux-musl-strip "$BIN" || true

SIZE=$(stat -c%s "$BIN")
printf 'OK: %s (%d KB)\n' "$BIN" $((SIZE / 1024))
file "$BIN"
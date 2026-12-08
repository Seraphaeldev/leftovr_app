#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

BUNDLE=build/linux/x64/release/bundle
BIN="$BUNDLE/leftovr"
RUST_SO=rust_core/target/release/libleftovr_core.so
BUNDLE_SO="$BUNDLE/lib/libleftovr_core.so"

needs_build() {
  [ ! -f "$BIN" ] && return 0
  find lib assets linux rust_core/src pubspec.yaml pubspec.lock -newer "$BIN" \
    -print -quit 2>/dev/null | grep -q .
}

needs_rust_build() {
  [ ! -f "$RUST_SO" ] && return 0
  [ -f "$BUNDLE_SO" ] && [ "$RUST_SO" -nt "$BUNDLE_SO" ] && return 0
  find rust_core/src rust_core/Cargo.toml rust_core/Cargo.lock -newer "$RUST_SO" \
    -print -quit 2>/dev/null | grep -q .
}

if needs_rust_build; then
  echo "Building Rust core..."
  (cd rust_core && cargo build --release)
fi

if needs_build; then
  echo "Building leftovr for Linux..."
  flutter build linux --release
fi

# Ensure the Rust core is bundled next to the Flutter libs.
if [ -f "$RUST_SO" ]; then
  mkdir -p "$BUNDLE/lib"
  cp -f "$RUST_SO" "$BUNDLE_SO"
fi

echo "Launching leftovr..."
exec "$BIN" "$@"

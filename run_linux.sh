#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

BIN=build/linux/x64/release/bundle/leftovr

# Rebuild when the sources changed. Checking only for a missing binary made
# this script keep launching a stale build after pulling new code, so merged
# fixes appeared not to work.
if [ ! -f "$BIN" ] || \
   [ -n "$(find lib assets linux pubspec.yaml pubspec.lock -newer "$BIN" -print -quit)" ]; then
  echo "Building leftovr for Linux..."
  flutter build linux --release
fi

echo "Launching leftovr..."
exec "$BIN"

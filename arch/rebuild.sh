#!/usr/bin/env bash
set -e
cd "$(dirname "$0")/.."

echo "Building Rust core..."
(cd rust_core && cargo build --release)

echo "Building Linux bundle..."
flutter build linux

echo "Building standalone expiry CLI..."
dart compile exe bin/expiry.dart -o build/linux/x64/release/bundle/leftovr-expiry

echo "Bundling Rust core library..."
cp -f rust_core/target/release/libleftovr_core.so build/linux/x64/release/bundle/lib/libleftovr_core.so

echo "Staging package sources..."
rm -rf arch/stage arch/src
mkdir -p arch/stage/bundle
cp -a build/linux/x64/release/bundle/. arch/stage/bundle/
cp linux/leftovr.desktop linux/assets/leftovr.png README.md arch/stage/
tar -czf arch/leftovr-bundle-1.0.0.tar.gz -C arch/stage .

echo "Building Arch package..."
cd arch
makepkg -f

echo
echo "Install with:"
echo "  sudo pacman -U $PWD/leftovr-1.0.0-1-x86_64.pkg.tar.zst"

#!/bin/bash
# dist/Kaisel-<sürüm>.dmg: Intel ve Apple Silicon. Yalnızca macOS'ta çalışır.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin

stage=$(mktemp -d)
app="$stage/Kaisel.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources" dist
lipo -create -output "$app/MacOS/kaisel" target/{aarch64,x86_64}-apple-darwin/release/kaisel
cp packaging/kaisel.icns "$app/Resources/"
sed "s/@VERSION@/$version/" packaging/Info.plist > "$app/Info.plist"
# shortcut: geçici imza, Apple uyarı gösterir; dağıtılacaksa Developer ID ile imzala ve onaylat.
codesign --force --sign - "$stage/Kaisel.app"
ln -s /Applications "$stage/Applications"
hdiutil create -ov -volname Kaisel -srcfolder "$stage" -format UDZO "dist/Kaisel-$version.dmg"

#!/usr/bin/env bash
# Assemble les binaires macOS x86_64 et arm64 en binaires universels.
# Le jeu tourne sous Rosetta 2 et charge la tranche x86_64 ; la tranche arm64
# prépare une éventuelle version native. À lancer après build.sh pour
# x86_64-apple-darwin et aarch64-apple-darwin.
set -euo pipefail
cd "$(dirname "$0")/../.."

dist="dist/universal-apple-darwin"
mkdir -p "$dist"
for file in liblogistrucks.dylib logistrucks-installer; do
    lipo -create \
        "dist/x86_64-apple-darwin/$file" \
        "dist/aarch64-apple-darwin/$file" \
        -output "$dist/$file"
    lipo -info "$dist/$file"
done

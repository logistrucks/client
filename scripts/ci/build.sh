#!/usr/bin/env bash
# Compile le plugin et l'installeur en release pour une cible, puis rassemble
# les fichiers livrables dans dist/<cible>/.
# Usage : scripts/ci/build.sh <cible>   (ex. x86_64-pc-windows-msvc)
set -euo pipefail
cd "$(dirname "$0")/../.."

target="${1:?Usage : $0 <cible>}"
cargo build --release --locked --target "$target" \
    --package logistrucks-plugin --package logistrucks-installer

out="target/$target/release"
dist="dist/$target"
mkdir -p "$dist"
case "$target" in
    *-windows-*)
        cp "$out/logistrucks.dll" "$out/logistrucks-installer.exe" "$dist/" ;;
    *-apple-darwin)
        cp "$out/liblogistrucks.dylib" "$out/logistrucks-installer" "$dist/" ;;
    *-linux-*)
        cp "$out/liblogistrucks.so" "$out/logistrucks-installer" "$dist/" ;;
    *)
        echo "Cible non prise en charge : $target" >&2
        exit 1 ;;
esac
ls -l "$dist"

#!/usr/bin/env bash
# Installe la chaîne Rust figée dans rust-toolchain.toml, plus les cibles
# demandées. Usage : scripts/ci/setup-rust.sh [cible…]
set -euo pipefail
cd "$(dirname "$0")/../.."

channel="$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)"
if [[ -z "$channel" ]]; then
    echo "Canal introuvable dans rust-toolchain.toml" >&2
    exit 1
fi

rustup toolchain install "$channel" --profile minimal --component clippy,rustfmt --no-self-update
if (($# > 0)); then
    rustup target add --toolchain "$channel" "$@"
fi
rustc --version

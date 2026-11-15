#!/usr/bin/env bash
# Formatage et lints stricts : tout avertissement fait échouer la CI.
set -euo pipefail
cd "$(dirname "$0")/../.."

cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

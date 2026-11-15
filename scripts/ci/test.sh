#!/usr/bin/env bash
# Tests unitaires et tests de contrat du protocole (fixtures partagées).
set -euo pipefail
cd "$(dirname "$0")/../.."

cargo test --workspace --all-features --locked

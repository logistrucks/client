#!/usr/bin/env bash
# Audit des dépendances : vulnérabilités, licences, doublons, provenance.
# Sans cargo-deny dans le PATH, télécharge la version figée ci-dessous et
# vérifie son empreinte SHA-256 avant de l'exécuter (Linux x86_64).
set -euo pipefail
cd "$(dirname "$0")/../.."

readonly VERSION="0.20.2"
readonly SHA256="9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f"

deny="$(command -v cargo-deny || true)"
if [[ -z "$deny" ]]; then
    archive="cargo-deny-${VERSION}-x86_64-unknown-linux-musl"
    workdir="$(mktemp -d)"
    trap 'rm -rf "$workdir"' EXIT
    curl --proto '=https' --tlsv1.2 -fsSL -o "$workdir/deny.tar.gz" \
        "https://github.com/EmbarkStudios/cargo-deny/releases/download/${VERSION}/${archive}.tar.gz"
    echo "${SHA256}  $workdir/deny.tar.gz" | sha256sum --check --strict
    tar -xzf "$workdir/deny.tar.gz" -C "$workdir"
    deny="$workdir/${archive}/cargo-deny"
fi

"$deny" --all-features check

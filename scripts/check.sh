#!/usr/bin/env bash
# Tout ce que la CI vérifie, en une commande, avant d'ouvrir une PR.
set -euo pipefail
cd "$(dirname "$0")"

./ci/lint.sh
./ci/test.sh
./ci/deny.sh

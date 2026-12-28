#!/usr/bin/env bash
# Mesure le coût CPU pur des transformations de pelouse, hors rendu GPU.
# Usage: ./outillage/bench_pelouse.sh [facteur_de_densite]
set -euo pipefail
cd "$(dirname "$0")/.."

facteur=${1:-1}
if ! [[ "$facteur" =~ ^[0-9]+([.][0-9]+)?$ ]] || [ "$facteur" = "0" ] || [ "$facteur" = "0.0" ]; then
    echo "Usage: $0 [facteur_de_densite_positif]" >&2
    exit 2
fi

echo "Benchmark CPU des pelouses (facteur $facteur), hors rendu GPU"
LEJEUX_BENCH_FACTEUR="$facteur" \
    cargo test -p game --lib bench_transformation_cpu -- --ignored --nocapture

#!/usr/bin/env bash
# Checklist obligatoire avant clôture d'étape (skill jalon).
# Verdict par ligne ; code de sortie 1 au premier problème détecté.
set -u
cd "$(dirname "$0")/.."
echec=0

echo "— palette"
python3 outillage/verifier_palette.py || echec=1

echo "— cargo fmt"
cargo fmt --all || echec=1

echo "— cargo clippy --all-targets"
sortie_clippy=$(cargo clippy --all-targets 2>&1) || echec=1
if grep -qE '^(warning|error)' <<<"$sortie_clippy"; then
    grep -E '^(warning|error)' <<<"$sortie_clippy"
    echo "  clippy: AVERTISSEMENTS PRÉSENTS"
    echec=1
else
    echo "  clippy: 0 avertissement"
fi

echo "— cargo test"
sortie_test=$(cargo test 2>&1) || echec=1
echo "$sortie_test" | grep -E 'test result:|scenarios \(|steps \(' | sed 's/^/  /'
if grep -q 'FAILED' <<<"$sortie_test"; then
    echo "  test: ÉCHECS"
    echec=1
fi

echo "— cargo test --test rendu"
sortie_rendu=$(cargo test --test rendu 2>&1) || echec=1
echo "$sortie_rendu" | grep -E 'rendu:|test result:|FAILED' | sed 's/^/  /'
if grep -q 'FAILED' <<<"$sortie_rendu"; then
    echo "  rendu: ÉCHECS"
    echec=1
fi

if [ "$echec" -eq 0 ]; then
    echo "VERDICT: tout est vert"
else
    echo "VERDICT: à corriger"
fi
exit "$echec"

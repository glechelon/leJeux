#!/usr/bin/env bash
# Build release Windows (cible GNU). Dépendances cachées dans
# target/x86_64-pc-windows-gnu : seules nos crates recompilent ensuite.
# Usage: outillage/build_windows.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target x86_64-pc-windows-gnu -j 2

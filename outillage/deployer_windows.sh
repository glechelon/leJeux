#!/usr/bin/env bash
# Déploie l'exe Windows avec ses assets (chemin_asset les résout depuis
# l'exe, assets doit être à côté). Usage: outillage/deployer_windows.sh
# [destination] — défaut : /mnt/c/Users/guich/lejeux
set -euo pipefail
cd "$(dirname "$0")/.."
destination=${1:-/mnt/c/Users/guich/lejeux}
exe=target/x86_64-pc-windows-gnu/release/game.exe
if [ ! -f "$exe" ]; then
    echo "exe absent : lancer outillage/build_windows.sh"
    exit 1
fi
mkdir -p "$destination"
cp "$exe" "$destination/"
rm -rf "$destination/assets"
cp -r assets "$destination/assets"
echo "Déployé dans $destination :"
ls -lh "$destination"

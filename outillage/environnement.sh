#!/usr/bin/env bash
# Installation des dépendances système du projet lejeux.
# Cible : Ubuntu LTS sous WSL2 (WSLg) — rejouable sans danger sur une
# installation existante. À exécuter juste après le clone du dépôt.
# Usage: ./outillage/environnement.sh

set -euo pipefail

sudo -v

# --- Outils de build -------------------------------------------------------
# build-essential : gcc + make, requis par les crates avec du C embarqué
# pkg-config      : détection des bibliothèques systèmes par les crates
# lld             : linker, référencé par .cargo/config.toml (-fuse-ld=lld)
# curl            : téléchargement de rustup
sudo apt-get update
sudo apt-get install -y build-essential pkg-config lld curl

# --- Rendu ------------------------------------------------------------------
# mesa-vulkan-drivers        : pilotes Vulkan. Sous WSL2 avec /dev/dxg,
#                              Mesa expose le GPU réel via son driver dzn
#                              (Vulkan→D3D12). Si vulkaninfo ne liste que
#                              llvmpipe, le rendu tombe en logiciel CPU.
# vulkan-validationlayers   : erreurs d'usage Vulkan détectées en build
#                              debug de wgpu — à traiter, pas à filtrer.
#                              (Nom Ubuntu ; Debian/Kali : vulkan-validation-layers)
# vulkan-tools               : vulkaninfo, pour vérifier ce qui est détecté.
# libxkbcommon0 + libxkbcommon-x11-0 : pilote clavier de winit (X11).
# libx11-xcb1, libxcursor1, libxrandr2, libxi6 : bibliothèques du backend
#                              X11 de winit — sans elles, panic au démarrage
#                              (« Failed to load one of xlib's shared
#                              libraries ») dès que le fallback X11 est pris.
sudo apt-get install -y \
    mesa-vulkan-drivers \
    vulkan-validationlayers \
    vulkan-tools \
    libxkbcommon0 libxkbcommon-x11-0 \
    libx11-xcb1 libxcursor1 libxrandr2 libxi6

# --- Rust -------------------------------------------------------------------
if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    . "$HOME/.cargo/env"
fi

echo
echo "Environnement installé. Vérifier ensuite :"
echo "  1. vulkaninfo --summary       → un GPU (dzn) et non seulement llvmpipe"
echo "  2. ./outillage/verifier.sh    → fmt, clippy, tests"
echo "  3. cargo run                  → fenêtre, puis F3 pour les FPS"

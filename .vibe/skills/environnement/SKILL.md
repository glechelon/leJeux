---
name: environnement
description: Charge ce skill au moindre problème d'affichage, de démarrage, de GPU ou de clavier dans le projet lejeux (WSL2/WSLg, wgpu, winit) — avant de déboguer dans le code.
---

# Environnement lejeux — WSL2 / wgpu / winit

## Contexte

Windows + WSL2 (Kali), affichage via WSLg (Wayland). Rendu Vulkan via Mesa.
Détails des décisions : voir DECISIONS.md.

## Rendu GPU

- **Pas de Dozen** (Vulkan→D3D12) dans les paquets Mesa de Kali : le rendu
  passe par **lavapipe/llvmpipe** (logiciel, CPU). Suffisant pour le dev,
  lent en charge ; ne pas en conclure que le moteur est lent.
- La couche de validation Vulkan est installée
  (`vulkan-validation-layers`) — les erreurs d'usage wgpu sont détectées en
  build debug : les traiter, pas les filtrer.
- Le warning `VK_EXT_physical_device_drm` manquant au démarrage est normal
  sous lavapipe ; il disparaîtra avec un vrai GPU.

## Affichage

- **Fenêtre noire ou rien à l'écran** : bug connu du compositeur WSLg.
  Solution vérifiée : **redémarrer WSL** (`wsl --shutdown` côté Windows) puis
  relancer `cargo run`. Ne pas chercher un bug moteur d'abord.
- **Cadre fantôme après maximisation** (bordure transparente de l'ancienne
  fenêtre qui reste par-dessus le contenu) : bug upstream WSLg
  (microsoft/wslg#1521), pas un bug moteur. Interaction normale. Contourner
  avec le backend X11 (`WINIT_UNIX_BACKEND=x11`) si cela gêne.
- Le pilote clavier de winit exige `libxkbcommon0` / `libxkbcommon-x11-0`
  (installés).

## Souris et clavier (winit)

- Wayland n'émet pas `DeviceEvent::MouseMotion` : les deltas souris sont
  calculés depuis `CursorMoved`. Fonctionne identiquement sous X11.
- Les warnings Wayland internes (`sctk_adwaita`, `calloop`) sont filtrés par
  défaut dans `main.rs` (`RUST_LOG` reste prioritaire pour déboguer).

## Outils manquants du snapshot Kali

- Pas de `rg` ni de `/usr/bin/time` : chercher avec `grep -rn`,
  chronométrer avec `date +%s` (avant/après).
- Pas de `mold` : le linker est **lld** (installé via apt, référencé dans
  `.cargo/config.toml` par `-fuse-ld=lld`).
- Pas de `curl` utile vers crates.io : pour sonder des versions de crates,
  projets jetables dans /tmp (`cargo new` + `cargo add crate@version` +
  `cargo tree -e normal | grep 'dep v'`).
- Toute compilation dépassant ~2 min passe en arrière-plan (process),
  jamais en bloquant.

## Choisir une version de crate compatible avec notre pile

La pile (wgpu 27, winit 0.30) contraint les versions des crates
d'adaptation (egui…). Recette vérifiée au M3c (egui) :

1. Projets jetables dans /tmp, un par version candidate, `cargo tree`
   sur chacun pour lire les versions transitives réelles.
2. Chercher la version dont les dépendances correspondent **exactement**
   aux nôtres — sinon cargo duplique la pile (deux wgpu compilés, types
   incompatibles).
3. Consigner la contrainte et son motif dans DECISIONS.md, avec la
   mention « à réévaluer à la prochaine montée de wgpu ».

## Moteur

- Ne jamais ajouter de dépendance sans justifier dans DECISIONS.md.
- Pièges d'API consignés dans DECISIONS.md (Rapier 0.36 : PhysicsWorld,
  glam natif ; gravité seulement en l'air ; scène physique = source de
  vérité du visuel). Les consulter avant de « corriger » un comportement
  qui a déjà coûté un débogage.
- Portabilité desktop garantie ; WASM hors objectif — ne pas introduire de
  code spécifique plateforme.

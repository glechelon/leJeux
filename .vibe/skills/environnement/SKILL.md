---
name: environnement
description: Charge ce skill au moindre problème d'affichage, de démarrage, de GPU ou de clavier dans le projet lejeux (WSL2/WSLg, wgpu, winit) — avant de déboguer dans le code.
---

# Environnement lejeux — WSL2 / wgpu / winit

## Contexte

Windows + WSL2 (Ubuntu, ex-Kali), affichage via WSLg (Wayland). Rendu
Vulkan via Mesa (PPA kisak-mesa). Détails des décisions : voir DECISIONS.md.

## Rendu GPU

- **GPU réel via Dozen (dzn, Vulkan→D3D12)** : les paquets Mesa des dépôts
  Ubuntu ne compilent pas dzn ; il vient du **PPA `ppa:kisak/kisak-mesa`**
  (à installer après `outillage/environnement.sh`). Vérifier avec
  `vulkaninfo --summary` : « AMD Radeon … (Dozen) » en GPU0, llvmpipe en
  GPU1 (fallback CPU).
- **wgpu cache dzn** (pilote non conforme) et retombe sur l'adaptateur
  GL/EGL de WSLg, qui plante (« Parent device is lost »). Le code du projet
  pose donc `InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER` — ne pas
  le « corriger ».
- **Tests de rendu sans harnais** (`harness = false` dans Cargo.toml) :
  le harnais libtest segfaulte en fin de thread avec cette pile Mesa —
  bug natif contourné, voir DECISIONS.md avant de « remettre le harnais ».
- La couche de validation Vulkan est installée
  (`vulkan-validationlayers`, nom Ubuntu) — les erreurs d'usage wgpu sont
  détectées en build debug : les traiter, pas les filtrer.
- Le warning `VK_EXT_physical_device_drm` manquant au démarrage est bénin ;
  le warning « dzn is not a conformant Vulkan implementation » aussi.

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

## Performance sous WSL2 (plafond structurel)

- Le FPS mesuré sous WSLg (~9 FPS à 1080p) est un **plafond de transport,
  pas un bug moteur** : sans `/dev/dri`, pas de DRI3, et le swapchain X11
  de Mesa recopie tout le framebuffer (~3,5 Mo) via un `writev` bloquant
  ~20 ms + futex ~10 ms par image. CPU-bound (92 % d'un cœur).
- **C'est l'issue wslg#1498** (« D3D12 GPU presentation falls to ~8 FPS
  at 640x480 due to system-memory readback ») : le chemin de présentation
  D3D12 de WSLg est CPU/readback-bound, limitation d'architecture de la
  première génération du vGPU. Ouvert, pas de correctif universel.
  Seul contournement signalé : mettre à jour le pilote GPU Windows
  (gain incertain, testé sur Intel).
- `/dev/dri/renderD128` n'existera pas dans WSL2 (architecture GPU-PV via
  `/dev/dxg` uniquement, cf. wslg#1531) : ne pas chercher à l'activer.
- **Ne pas mettre à jour WSL vers 3.x** : régression de perf OpenGL
  documentée (WSL#41756, après 2.7.14). Rester en 2.7.x tant que rien
  n'impose le contraire.
- Aucun réglage `.wslconfig` n'améliore ce chemin de présentation.
  Uniquement utile : `memory`/`swap` si la RAM manque (machine à 2,8 Go
  alloués : builds avec `-j 2`, sinon la machine swappe).
- Conséquences : couper la validation Vulkan n'y change rien, Wayland est
  pire que X11 (5 FPS), et **optimiser le moteur pour ce plafond est une
  impasse**. Ne pas dépenser de temps moteur dessus.
- Le vrai test de performance est l'exe Windows natif (cross-compile,
  section suivante) : rendu D3D12 natif, présentation DXGI.

## Cross-compilation Windows (plafond FPS contourné)

1. `sudo apt-get install -y mingw-w64` (par l'utilisateur) +
   `rustup target add x86_64-pc-windows-gnu`.
2. Build : `cargo build --release --target x86_64-pc-windows-gnu`
   (long la première fois — l'utilisateur le lance ; les caches des
   cibles Linux et Windows sont séparés, aucune invalidation croisée.
   Incrémental ensuite : seules nos crates recompilent).
3. Déployer l'exe **avec le dossier `assets/` à côté** sur Windows
   (`chemin_asset` résout les assets par remontée depuis l'exe) :
   copier vers `/mnt/c/...`, l'utilisateur lance sur le bureau Windows
   (fenêtre native).
- **Résultat mesuré : 60 FPS** (limite d'écran) sur D3D12 natif —
  ce circuit est la référence pour tout test de performance, pas WSL.
- Risque connu : édition de liens de `windows-sys` en cible gnu — à
  déboguer si le premier build échoue.

## Méthode de débogage (leçon de session)

- **Web d'abord** : avant d'ouvrir gdb/strace sur un problème
  d'affichage, de perf ou de GPU, passer ~5 min à chercher si le
  symptôme est connu (WSL2, WSLg, Mesa, wgpu). La recopie framebuffer
  X11 de WSLg et le crash EGL « Parent device lost » étaient documentés.
- Lire ce skill et DECISIONS.md avant de « corriger » un comportement
  qui a déjà coûté un débogage.
- Si une piste demande trop de bricolage pour un gain incertain, la
  signaler comme impasse probable à l'utilisateur plutôt que de
  s'y enfoncer.

## Souris et clavier (winit)

- Wayland n'émet pas `DeviceEvent::MouseMotion` : les deltas souris sont
  calculés depuis `CursorMoved`. Fonctionne identiquement sous X11.
- Les warnings Wayland internes (`sctk_adwaita`, `calloop`) sont filtrés par
  défaut dans `main.rs` (`RUST_LOG` reste prioritaire pour déboguer).

## Outils du snapshot Ubuntu

- Pas de `rg` : chercher avec `grep -rn`. (`/usr/bin/time` et `curl` sont
  là.)
- Pas de `mold` : le linker est **lld** (installé via apt, référencé dans
  `.cargo/config.toml` par `-fuse-ld=lld`).
- Pour sonder des versions de crates, projets jetables dans /tmp
  (`cargo new` + `cargo add crate@version` + `cargo tree -e normal | grep 'dep v'`).
- Les processus d'arrière-plan (`tools.process.start`, `nohup … &`) sont
  **refusés par la politique de session** : ne pas insister. Les builds
  longs (cross-compile, première compilation complète) sont lancés par
  l'utilisateur dans son terminal — donner la commande exacte.
- Les commandes `sudo` passent par l'utilisateur (installer mingw-w64,
  PPA, paquets) : donner la commande, attendre confirmation.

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

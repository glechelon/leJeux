# DECISIONS

Décisions structurantes, datées, avec leur raison. Une décision peut être
révisée : on ajoute une entrée, on ne réécrit pas l'historique.

## 2026-12-13 — Stack technique initiale

- `wgpu` (rendu), `winit` (fenêtre), `glam` (math 3D) pour M0.
- Raisons : standards de l'écosystème Rust, maintenancement actif,
  exposition directe des concepts GPU (pédagogie recherchée).
- **Différées jusqu'à besoin réel** : `rapier3d` (jalon personnage/collisions),
  `gltf` + `serde`/`ron` (jalon assets), `kira` (jalon audio),
  `egui` (éditeur/debug).
- Règle : chaque dépendance est ajoutée quand elle devient nécessaire,
  avec une entrée ici.

## 2026-12-13 — Workspace `engine` + `game` dès le départ

Deux crates plutôt qu'un seul : frontière de compilation explicite qui garantit
l'indépendance moteur/jeu, pour un coût quasi nul (pas de traits ni de
génériques pour l'instant). Réversible à faible coût si la séparation s'avère
prématurée.

## 2026-12-13 — Environnement de développement : WSL2

- WSLg fournit l'affichage fenêtré et PulseAudio (audio OK pour plus tard).
- Rendu GPU : pilote Vulkan requis. `mesa-vulkan-drivers` fournit Dozen
  (Vulkan sur D3D12, GPU réel) et lavapipe (rendu logiciel, filet de sécurité).
- **Verdict M0 (test réel) :** wgpu s'initialise et rend via **llvmpipe
  (lavapipe, rendu logiciel CPU)**. Le pilote Dozen est absent des paquets
  Mesa de Kali (pas d'ICD `dzn`), donc pas d'accès au GPU Windows pour
  l'instant. Acceptable pour M0-M2 ; à réévaluer si les performances
  deviennent un facteur (pistes : Mesa plus récent, ou ICD D3D12 de
  Microsoft installé manuellement).
- Manquait aussi `libxkbcommon0` / `libxkbcommon-x11-0` (requis par winit
  pour le clavier) — installés.

## 2026-12-13 — `pollster` pour l'initialisation GPU

L'API wgpu d'initialisation (adapter/device) est async. Le blocage est limité
au démarrage ; `pollster` est la dépendance canonique minimale pour ça,
préférée à un runtime async complet (tokio) ou à un polling fait main.

## 2026-12-13 — Conventions de nommage et de commentaires

- Identifiants en français sans accents pour tout ce qui nous appartient ;
  les noms hérités de wgpu/winit restent en anglais pour rester alignés avec
  la documentation officielle et les messages d'erreur.
- Commentaires au strict minimum : le code s'exprime seul, la pédagogie vit
  dans les échanges et DECISIONS.md.
- Code M0 refactoré en conséquence et revérifié (build sans erreur ni
  avertissement, rendu testé).

## 2026-12-13 — BDD avec cucumber, introduit au jalon M2

- Crate retenue : `cucumber` (cucumber-rs), référence de l'écosystème Rust
  pour le BDD Gherkin.
- Cible : comportements de gameplay (déplacement, collisions, dialogues),
  pas le rendu visuel.
- Conséquence d'architecture assumée : à M2, la simulation (physique,
  logique d'entités) sera séparée du rendu pour être testable headless.
- Pas introduit avant M2 : aucun comportement observable n'existe encore à
  M1, les scénarios seraient de la façade.

## 2026-12-13 — Stratégie de test par niveau

- **Moteur (`engine`) : tests unitaires natifs** (`#[cfg(test)]`), au fil de
  l'eau dès qu'une logique pure apparaît (premier cas : caméra orbitale à
  M1). Le code de câblage wgpu/winit sans logique propre n'est pas testé.
- **Jeu (`game`, dès M2) : scénarios cucumber** sur les comportements de
  gameplay observables.
- **Rendu : ni l'un ni l'autre pour l'instant** — vérification par le rendu
  lui-même ; tests d'image de référence éventuels plus tard.
- Règle : cucumber teste ce que le jeu fait, les tests unitaires vérifient
  comment le moteur le calcule. Pas de redondance entre niveaux.

## 2026-12-13 — M1 : dépendances et choix de rendu

- **`glam`** réintroduit : les matrices vue/projection de la caméra en
  dépendent directement. **`bytemuck`** : copie sûre des uniforms
  CPU→GPU (repr(C) → octets), usage strictement limité à ça.
- **Depth buffer dès M1** (Depth24Plus, comparaison Less) : indispensable
  dès le premier volume, évite de s'en apercevoir trop tard.
- **Culling de faces désactivé** pour M1 : le cube est généré en code,
  le tri par profondeur suffit ; le culling reviendra avec les assets glTF.
- **Éclairage Lambert simple** dans le fragment shader (directionnelle
  fixe, ambiant 0.15) : juste assez pour lire le volume ; PBR attendra M3.
- **Entrées souris via `CursorMoved`** (deltas calculés manuellement) et
  non `DeviceEvent::MouseMotion` : ce dernier n'est pas émis sous Wayland,
  la session WSLg tournant sur Wayland. Fonctionne identiquement sous X11.
- Les géométries (cube, sol) sont construites côté `game` (`scene.rs`) :
  le moteur rend des maillages, il ne connaît pas de primitives.
- Les maillages sont créés à la première frame (le device n'existe qu'après
  l'init GPU, qui est async).

## 2026-12-13 — Outillage qualité

- **`cargo clippy` + `cargo fmt`** : zéro avertissement exigé à chaque jalon.
- **`cargo-llvm-cov`** pour la couverture. Bilan M1 : 91,9 % sur la logique
  pure (camera.rs), 0 % sur le câblage GPU/événements — attendu, ce code se
  vérifie par le rendu. La couverture n'est une métrique utile que sur la
  logique de simulation (à partir de M2).
- **Vérification visuelle automatique** (rendu offscreen + assertions sur
  pixels, steps cucumber) : mise en place à M2 avec la frontière
  simulation/rendu qui la rend possible.

## 2026-12-13 — M2 : personnage kinematique Rapier, pas de corps dynamique

- `rapier3d` 0.36 : le personnage est un corps **kinematique position-based**
  déplacé par `KinematicCharacterController::move_shape` (casting de forme,
  glissement, détection d'appui au sol). Un corps dynamique avec capsule
  aurait posé des problèmes de rotation/friction non désirés pour un
  contrôleur de jeu.
- **Gravité gérée manuellement** (constante du jeu, non celle de Rapier) :
  elle ne s'applique qu'en l'air. Au sol, déplacement souhaité nul → le
  contrôleur dé-pénètre proprement. Appliquer la gravité en permanence
  provoquait un enfoncement progressif dans le sol (le contrôleur ne
  dé-pénètre que si le déplacement demandé est quasi nul) — bug détecté
  par le TU de chute, corrigé par cette règle.
- **Glissement de version API** : Rapier 0.36 a remplacé `World` par
  `PhysicsWorld` et utilise `glam` nativement (`Vector = Vec3`, `Pose`),
  ce qui élimine toute conversion nalgebra. `glam` du workspace aligné sur
  0.33 pour n'avoir qu'une seule version. wgpu attend un NDC Z∈[0,1] :
  matrices de projection de `glam::camera::rh::proj::directx`.
- **La scène physique (`simulation::schema`) est la source de vérité** :
  la scène visuelle (`scene.rs`) en dérive ses maillages, dimensions et
  positions. Une première version où les obstacles visuels restaient à
  l'origine cachait le personnage — détecté par le test de rendu offscreen,
  d'où l'intérêt de ce test dès M2.

## 2026-12-13 — M2 : stratégie de test effective

- **TU simulation** (`game/src/simulation/tests.rs`) : 4 tests headless
  (avancer, rester au sol, mur, chute + atterrissage après téléportation).
- **Cucumber en français** (`# language: fr` supporté nativement par le
  parseur gherkin) : `tests/features/deplacement.feature`, 3 scénarios,
  harnais `tests/cucumber.rs` avec `harness = false` (le harnais libtest de
  Cargo écraserait sinon le `main` de cucumber).
- **Rendu offscreen** (`tests/rendu.rs`) : device headless (lavapipe),
  rendu 640×360, assertions sur les pixels orange du personnage. Couvre le
  câblage GPU que ni les TU ni cucumber n'atteignent.
- **Entrées clavier dans `engine`** (`EntreesClavier`, ZQSD + WASD +
  flèches) : la traduction touche→intention est une préoccupation de
  plateforme ; la simulation reçoit une structure `Entrees` abstraite.

## 2026-12-13 — M3a : import glTF dans le moteur, sans textures

- **`gltf` (crate engine)** : parsing glTF/GLB, Rust pur, référence de
  l'écosystème. Entrée au moment prévu par la roadmap (assets).
- **Le format de fichier ne traverse pas la frontière engine/game** :
  `graphique::modele_gltf` produit des `Maillage` + matrices locales ; `game`
  ne voit jamais les types glTF.
- **Hiérarchie aplatie en matrices** : chaque primitive glTF devient un
  sous-maillage avec sa matrice de nœuds composée au parent. Peaux et
  animations ignorées (pas de besoin).
- **Pas de textures en M3a** : la `base_color_factor` du matériau est cuite
  dans la couleur des sommets (le pipeline actuel n'a pas de sampler). Un
  modèle texturé s'affiche en couleurs plates ; le support réel des textures
  viendra quand M3b en aura le besoin. Un avertissement est émis.
- **`Maillage` accepte indices u16 ou u32** : les modèles réels dépassent
  65 536 sommets. Le format d'index est porté par le maillage (les sites de
  dessin ne codent plus `Uint16` en dur).
- **Asset de test auto-produit** (`assets/cube_test.gltf`, buffer embarqué
  en base64) : évite une dépendance réseau et un asset binaire tierce.
  Résolution des chemins via `CARGO_MANIFEST_DIR` (le répertoire courant
  varie selon d'où on lance cargo).
- **Leçon de débogage** : un asset de test mal cuit (offsets bufferViews
  erronés) donnait des indices absurdes → maillage invisible, sans erreur
  GPU. Le TU qui vérifie les *valeurs* des indices (pas seulement leur
  nombre) est ce qui a localisé le bug ; il reste en garde-fou.

## 2026-12-13 — M3b : scène déclarée en RON, colliders explicites


- **`serde` + `ron` ajoutés côté `game` seulement** : le format de fichier
  est une affaire de contenu de jeu ; `engine` n'en sait rien. DTO
  (`DonneesScene`…) renommés par serde vers `Scene`, `Sol`, `Boite`,
  `Modele` dans le fichier, avec `deny_unknown_fields` (une faute de
  frappe dans le RON est une erreur, pas un silence).
- **Conventions RON apprises à l'usage** : un tableau serde de taille
  fixe `[f32; 3]` s'écrit comme un tuple `(x, y, z)` dans le fichier ;
  `Option` s'écrit `Some(...)` explicitement (pas de `null` implicite).
- **Colliders des modèles glTF déclarés explicitement dans la scène**
  (option `collision = Some((dx, dy, dz))`) plutôt que générés
  automatiquement (hull convexe) : le créateur de niveau sait ce qui doit
  bloquer ; l'auto-génération reviendra si le besoin devient réel.
- **Scène embarquée pour les tests headless** : `embarquee()` via
  `include_str!` sur le vrai fichier — les TU et cucumber testent le
  même contenu que le jeu, sans toucher au disque ni au chemin d'assets.

## 2026-12-13 — M3c : egui pour l'interface de l'Assistant

- **Besoin** : afficher du texte dans la fenêtre (le chat de l'Assistant) —
  le pipeline ne sait dessiner que des triangles 3D.
- **`egui` + `egui-wgpu` + `egui-winit` 0.33** : GUI en mode immédiat,
  re décrite chaque frame. L'état réel du dialogue reste dans la simulation
  (Rust pur, testable) ; egui n'est qu'une fonction d'affichage — la
  frontière simulation/rendu est conservée.
- **Version 0.33 imposée par la pile** : egui-wgpu 0.33 dépend de wgpu 27.0.1
  (la nôtre) et egui-winit 0.33 de winit 0.30 (la nôtre). Les versions plus
  récentes (0.34-0.38) exigent wgpu 29/30 → duplication de la pile. À
  réévaluer ensemble à la prochaine montée de wgpu.
- **Intégration moteur** : `graphique::interface` (InterfaceEcran) enveloppe
  egui sans exposer ses types hors du moteur qu'à travers `egui::Context`
  dans le callback d'affichage. Passe 2D espace écran (pas de depth buffer),
  dessinée dans la même passe que la 3D, après les maillages.
- **Routage des événements** : egui-winit reçoit les entrées et peut les
  consommer (clic dans l'UI, saisie clavier) — alors le jeu ne les voit pas.
  Échap reste traité côté moteur avant egui.
- **Pièges appris** : première frame d'une fenêtre flottante = état +
  animation d'apparition, aucune forme peinte ; il faut une frame d'avance.
  Les deltas d'atlas de fontes de cette frame doivent quand même être
  chargés (sinon `Tried to update a texture that has not been allocated`).
- **Passe UI séparée obligatoire** : dessiner l'egui dans la même passe que
  la 3D échoue à la validation wgpu (notre passe a un attachment
  `Depth24Plus`, le pipeline egui n'en a pas). L'UI est donc rendue dans
  une seconde passe sur la même image, `LoadOp::Load` (l'image 3D est
  conservée), sans attachment de profondeur.
- **Bug corrigé au passage — téléport inefficace** : `teleporter` utilisait
  `set_next_kinematic_position`, que le prochain `deplacer` écrase (il
  repose sur la position committée + translation). Le test de gravité ne le
  détectait pas : ses assertions passent avec ou sans téléport effectif.
  Correction : `set_translation(position, wake_up)` — application
  immédiate. Leçon : un test qui « passe » ne prouve pas ce qu'il croit
  tester ; le nouveau TU de portée du rebelle expose le bug.
- **Warning `linear (sRGBA aware) framebuffer` assumé** : notre surface est
  en `Bgra8UnormSrgb` (choix M1 pour la cohérence des couleurs) et egui
  préférerait un framebuffer linéaire pour son mélange de couleurs.
  Conséquence : bords du texte d'anti-aliasing légèrement dégradés, non
  visible à notre échelle. La vraie correction (cible 3D linéaire
  intermédiaire + egui sur la swapchain) attendra d'en voir l'effet réel.
- **Coût** : arbre de dépendances conséquent (epaint, ecolor…), accepté car
  l'éditeur de scènes prévu réutilisera la même intégration.

## 2026-12-13 — Optimisation du temps de compilation

Mesures (`cargo test --timings`) : la pile wgpu + naga représentait ~90 %
du coût des builds de dépendances ; l'essentiel du coût des runs
incrémentaux était l'édition de liens.

- **`debug = "line-tables-only"`** (notre code) et **`debug = false`**
  (dépendances) dans `[profile.dev]` : la debuginfo complète à
  `opt-level = 3` est un coût majeur de codegen. Compromis assumé : pas de
  pas-à-pas dans les deps (backtraces restent lisibles) ; `debug = 2`
  ponctuellement si besoin.
- **`opt-level = 3` des deps conservé** : c'est lui qui garde rapier et le
  rendu rapides dans les tests ; baisser aurait économisé peu de compilation.
- **Linker `lld`** (`.cargo/config.toml`, `-fuse-ld=lld`) : mold n'est pas
  packagé dans le snapshot Kali ; lld donne l'essentiel du gain.
- **Résultat** : run incrémental complet `cargo test` passé de ~45-50 s à
  **4 s**. Le build à froid complet (369 unités, ~14 min) n'arrive qu'aux
  changements de dépendances.
- **Workflow** : `cargo check` entre deux édits (pas de codegen), `cargo test`
  pour la vérification complète.

## 2026-12-13 — Posture de portabilité

- **Desktop natif (Linux/Windows/macOS) garanti par construction** : wgpu
  choisit le backend natif (Vulkan/DX12/Metal) automatiquement ; le code
  ne fait aucune hypothèse de plateforme (vérifié jusqu'ici, à maintenir).
- **WebAssembly hors objectif**, y compris pour la démo : il exigerait un
  travail dédié (pas de `block_on` au navigateur, boucle d'événements
  différente) sans bénéfice pour le projet.
- Vigilances permanentes pour la préserver :
  - `Features::empty()` / `Limits::default()` : ne demander que le minimum,
    justifier chaque ajout ;
  - present modes et formats : toujours prévoir un fallback ;
  - assets : passer par un système d'assets, jamais de chemins absolus
    (à partir du jalon glTF).

## 2026-12-13 — Boucle de simulation à pas fixe (accumulateur)

- **Problème découvert en vérifiant M3c** : la simulation recevait un `dt`
  fixe de 1/60 s par **image rendue**, alors que la boucle tourne au rythme
  que la machine permet. Sous 60 FPS (passe egui en plus, lavapipe), le
  personnage ralentissait réellement ; au-dessus, il accélérait.
- **Choix : pas fixe avec accumulateur** plutôt que dt variable. La
  simulation avance par pas de 1/60 s, autant de fois que le temps réel
  mesuré l'exige (`engine::pas_fixe`), le rendu reste une fois par image.
  Déterministe avec Rapier, cohérent avec la frontière simulation/rendu.
- **dt réel plafonné à 100 ms** dans `application.rs` : une stall ne fait
  jamais rattraper plus de ~6 pas — pas de spirale de la mort, pas de
  traversée de mur en une image.
- **Compteur de FPS** : calculé côté engine, overlay egui en haut à droite,
  basculé avec F3 (caché par défaut, comme les overlays de debug standard).
- **Docker écarté pour le jeu** : les problèmes d'environnement observés
  (libs X11, compositeur WSLg) vivent côté hôte et ne sont pas réglés par
  un conteneur ; les sockets Wayland/X11 et les drivers Mesa traversent la
  frontière. Alternative retenue : script de dépendances système versionné
  (à écrire) + skill environnement. Réévaluer pour Blender headless (M3d),
  cas idéal de conteneur sans interface.

## 2026-12-15 — Environnement reconstruit : GPU réel sous WSL2 (Dozen)

- **Install fraîche sous Ubuntu (WSL2)** : `outillage/environnement.sh`
  corrigé — le paquet des couches de validation s'appelle
  `vulkan-validationlayers` sur Ubuntu (nom Debian/Kali :
  `vulkan-validation-layers`) ; l'ancien nom faisait mourir le script
  avant l'installation de Rust.
- **Rendu GPU réel : Mesa « kisak-mesa » PPA** (recommandation
  communautaire WSL2). Les dépôts Ubuntu ne compilent pas le pilote dzn
  (Dozen : Vulkan→D3D12 via /dev/dxg) ; le PPA l'inclut.
  `vulkaninfo --summary` montre alors « AMD Radeon RX Vega 10 (Dozen) ».
  Réversible : `ppa-purge ppa:kisak/kisak-mesa`. À réévaluer si Ubuntu
  intègre dzn un jour.
- **wgpu cache dzn** (non conforme Vulkan, conformance 0.0.0) et retombe
  sur l'adaptateur GL/EGL de WSLg, qui meurt (« Parent device is lost »).
  Correctif : `InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER` sur
  les instances du jeu (`contexte.rs`) et des tests. Conséquence : dzn est
  utilisé tel quel — en cas de comportement suspect du rendu, tester
  d'abord `MESA_VK_DEVICE_SELECT` ou forcer llvmpipe pour discerner
  bug moteur vs bug pilote.
- **Tests de rendu sans harnais** (`harness = false`,
  `interface_rendu`, `rendu`) : sous le harnais libtest (thread
  secondaire + TLS spawn hooks), le thread de test segfaulte en fin de
  vie — un destructeur TLS saute dans la mémoire des pilotes Mesa
  déchargés. Diagnostiqué par gdb/strace : le test réussit intégralement,
  le crash est dans la tear-down du thread. Sur le thread principal, le
  même code passe. Contournement local en attendant un upstream corrigé
  (std spawn-hook TLS × Mesa kisak 26.3) ; à réessayer avec harnais à la
  prochaine montée de Mesa/std.
- Le compteur de FPS sous dzn n'est plus limité par lavapipe : ne pas
  interpréter un FPS élevé comme un changement moteur.

## 2026-12-16 — Plafond ~9 FPS sous WSL2 : présent via socket X, pas le moteur

- Symptôme : ~9 FPS (X11), ~5 (Wayland), un cœur saturé. Validation wgpu
  coupée : aucun changement — ce n'est pas elle.
- Mesures (gdb/strace) : le rendu passe bien par dzn (GPU réel) ; le goulot
  est le present. Sans `/dev/dri` (WSL2 n'expose que `/dev/dxg`), Mesa ne
  peut pas partager de buffer GPU avec XWayland (pas de DRI3) : le swapchain
  X11 recopie tout le framebuffer dans le socket X à chaque image
  (`writev` bloquant ~20 ms + contention futex ~10 ms → plafond ~9 FPS).
- Structurel à WSL2, indépendant du moteur. Sur matériel natif, le present
  passe par le GPU. Options acceptées : fenêtre plus petite (coût
  proportionnel aux pixels), ou lancer l'exécutable sur Windows natif
  (backend DX12, present DXGI).
- À tester demain : cross-compilation Windows depuis WSL
  (`mingw-w64` + cible `x86_64-pc-windows-gnu`), l'exécutable tournant sur
  le bureau Windows contourne entièrement ce chemin.

## 2026-12-17 — Plafond FPS levé : exécutable Windows natif à 60 FPS

- Le plafond ~9 FPS est **l'issue wslg#1498** : le present D3D12 de WSLg
  fait un readback CPU de la surface à chaque image, limitation
  d'architecture de la première génération du vGPU. Aucun réglage
  `.wslconfig` n'y change rien ; `/dev/dri` est architecturalement
  impossible (GPU-PV via `/dev/dxg` uniquement, cf. wslg#1531).
- Ne pas mettre à jour WSL vers 3.x (régression perf OpenGL, WSL#41756) ;
  rester en 2.7.x.
- **Cross-compilation validée** : `mingw-w64` + cible
  `x86_64-pc-windows-gnu`, déploiement `game.exe` + `assets/` sur
  Windows. Mesuré : **60 FPS** (limite de rafraîchissement) sur D3D12
  natif. Le moteur n'était pas en cause ; c'est le circuit de référence
  pour tout test de performance.
- Machine hôte : 2,8 Go de RAM alloués à WSL — builds avec `-j 2`, sinon
  le swap gèle la machine. Builds longs lancés par l'utilisateur.
- Découvert au passage : `chemin_asset` compilait un chemin absolu Linux
  (`CARGO_MANIFEST_DIR`) dans l'exe — bug de portabilité, corrigé en
  résolution relative à l'exécutable.

## 2026-12-18 — M3d : pipeline texturé (UV, sampler, facteur matériau)

- **Aucune nouvelle dépendance** : `gltf::import` décode déjà les images
  (pixels via sa propre dépendance `image`) ; conversion vers RGBA8
  maison pour R8G8B8A8 / R8G8B8 / R8, formats 16/32 bits refusés avec
  message clair.
- `Sommet` gagne `uv: [f32; 2]` (location 3) ; géométries procédurales
  en `[0.0; 2]`.
- Nouveau `group(2)` : texture + sampler (filtering). Chaque `Maillage`
  porte son bind group ; **texture blanche 1×1 en fallback** pour les
  maillages sans texture — un seul chemin shader pour les deux cas.
- Shader : `couleur = texture(uv) × couleur_du_materiau × lumière` — le
  `base_color_factor` se multiplie avec la texture au lieu d'être cuit
  en couleur de sommet seule.
- Plomberie : struct `Dispositions { modele, texture }` (remplace le
  layout modèle seul) ; `queue` threadée jusqu'aux constructeurs
  (`Maillage`, `ModeleGltf::charger`, `Scene::construire`) — nécessaire
  à l'upload `queue.write_texture`.
- Asset de test `assets/mire_texture.gltf` (quad au sol, texture 8×8 à
  4 quadrants) généré par `outillage/generer_mire_texture.py`
  (reproductible). Preuve offscreen : les 4 couleurs sont détectées à
  l'écran (`rendu: texture 4 couleurs — ok`), le fallback blanc est
  couvert par le test du cube glTF existant.
- Critère M3d partiellement validé : pipeline prouvé, reste la
  vérification visuelle avec un modèle réel (multi-matériaux).

## 2026-12-19 — M3i/M3j : chibi custom, animation procédurale, pas de skinning

- **Style chibi** (proportions type Zelda) pour les personnages, cohérent
  avec l'esthétique diorama toy-like de VISION.md. Modèles produits en
  **custom scriptée** (Blender headless, scripts Python versionnés dans
  `outillage/`), membres en **nœuds séparés** pour permettre l'animation.
- **Animation procédurale, sans skinning** : les pièces rigides pivotent
  autour de leurs articulations (rotation des jambes/bras au fil du pas,
  idle subtil), calculées en Rust et testables headless. Le skinning
  (maillage unique déformé par des os, poids par vertex, matrices d'os
  dans le shader) serait le jalon moteur le plus technique du projet,
  pour un gain visuel non nécessaire à un look jouet assumé.
  **Révisitable** si un besoin concret apparaît : animations fluides
  organiques, ou exploitation de catalogues de modèles animés existants
  (les packs Quaternius sont livrés skinnés avec animations).
- **Textures custom scriptées privilégiées** aux assets externes pour le
  décor (façades, enseignes néon, sol) : même pattern que
  `generer_mire_texture.py`, itération script → vérification visuelle.
- **M4 simplifié et scindé** : M4a = capture du joueur via le dialogue
  avec le rebelle (une seule rencontre pour la démo, au lieu de
  « plusieurs rencontres » de VISION.md) → fondu au noir → changement de
  scène ; M4b = scène solarpunk + démo de bout en bout.

## 2026-12-19 — M3g : ciel procédural, lumières du RON, néons émissifs

- **Ciel = pipeline triangle plein écran** (`graphique/ciel.rs`), dessiné
  en premier sans écriture de profondeur. La direction du rayon de vue est
  reconstruite par pixel via l'**inverse de la vue-projection** (deux
  unproject de NDC z=0 et z=1). Dégradé horizon/zénith + étoiles
  **procédurales** : hash sur une grille 3D de la direction, chaque étoile
  est placée **angulairement** (`normalize(cellule + aléatoire)`) pour
  tomber sur la sphère céleste — un placement en volume 3D la fasse
  rater la coquille et rester invisible. Aucun asset.
- **Éclairage déclaré dans le RON** : `Ambiance` (ambiant, lune
  directionnelle) et `Neon` (boîte émissive + lumière ponctuelle
  assortie). Uniforme dédié `group(3)`, **8 lumières ponctuelles max**,
  atténuation quadratique avec coupure de portée, illumination
  **multiplicative** de la couleur de base (les teintes sont préservées).
  Tampon initialisé sur l'ancien éclairage en dur pour ne pas casser les
  tests offscreen existants.
- **Émissif = drapeau dans l'uniforme modèle** (offset 64, tampon passé de
  64 à 80 octets) : le fragment retourne la couleur de base sans
  illumination. `definir_modele` n'écrite que les 64 octets de matrice,
  le drapeau persiste.
- **Bloom différé** (note dans ROADMAP.md, jalon dédié à planifier).
- **Leçon de test** : une caméra orbitale peut se placer **à l'intérieur
  d'un immeuble** (culling désactivé) et recouvrir l'écran de ses parois
  intérieures —symptôme : ciel et néons « invisibles ». Les tests ciel
  utilisent un regard vers le sud ouvert et un néon de face.

## 2026-12-19 — Devantures : texture procédurale scriptée (option B)

- Les néons en barres de couleur étaient jugés trop grossiers. Après
  hésitation entre composition géométrique (A) et texture scriptée (B),
  **B est retenue** : look de vraie devanture (enseigne, vitrine, porte).
- `outillage/generer_devanture.py` (Python pur, struct+zlib comme le
  générateur de mire M3d, sans PIL) génère `assets/textures/devanture.png` :
  devanture **grayscale** 128×128 (cadre, pseudo-lettrage lumineux,
  vitrine quadrillée, porte).
- **Une texture grayscale teintée par la couleur de chaque devanture** :
  le shader multiplie déjà texture × couleur de sommet (M3d), une seule
  texture sert donc toutes les variantes colorées ; la `couleur` du RON
  donne aussi la lumière ponctuelle projetée.
- **Crate `image` ajoutée à `engine`** (`charger_image`) pour décoder les
  PNG custom : déjà présente dans l'arbre via `gltf` (0.25.10), aucun
  nouveau paquet compilé.
- Quad UV dédié (`geometrie_quad_facade`, v=0 en haut) + drapeau
  d'émission existant (pleine luminosité).

## 2026-12-19 — Devantures thématiques : bar, magasin, police

- À la demande : les enseignes génériques sont remplacées par des icônes
  dessinées en Python pur dans `generer_devanture.py` (qui génère désormais
  trois textures) — **bar** : chope de bière (mousse, anse en anneau),
  **magasin** : panier trapézoïdal tressé avec anse, **police** : badge de
  sheriff (étoile à 5 branches remplie par ray casting, médaillon central).
- Affectation dans le RON : bar orange au mur nord, magasin magenta à
  l'ouest, police cyan à l'est. Les icônes sont des silhouettes
  lumineuses teintées par la couleur de la devanture.

## 2026-12-19 — Devantures : texte pixel en plus de l'icône, correctif bar

- **Texte en plus de l'icône** : mini-font pixel **5×7 versionné dans le
  script** (glyphes en dur, aucune police externe ni PIL) — BAR, MAGASIN,
  POLICE dessinés sous l'icône, en pixels lumineux.
- **Correctif** : la devanture bar était plaquée 5 cm **dans** le mur de
  référence (quad invisible, seule sa lumière ponctuelle sortait — orange
  sans icône). Avancée de 5 cm devant la face du mur. Garde-fou : test de
  rendu de face sur la devanture bar.

## 2026-12-19 — M3h : ruelle texturée et limites de scène

- **Une structure `Boite` unifiée** pour le décor : `texture` optionnelle sur
  `Sol` et `Boite`, puis `collision` et `visuel` sur `Boite` (vrais par
  défaut). Cela couvre les façades texturées, le trottoir sans collider et les
  collisions invisibles sans dupliquer trois listes spécialisées.
- **UV sur les géométries procedurales** du cube et du plan. Les textures
  passent par le chemin `charger_image` → `Maillage` existant ; aucune nouvelle
  dépendance ou refonte du pipeline GPU.
- **`outillage/generer_ruelle.py`** produit en Python pur des textures réellement
  HD : quatre façades 512×512, asphalte 1024×1024, trottoir 256×256 et vues de
  gratte-cieux 2048×1024. Des tours arrière-plan sont visuelles uniquement
  (`collision: false`).
- **Le mur central `mur_reference` est supprimé**, avec son collider et ses
  tests dédiés. Le bar est déplacé sur la façade ouest d'un immeuble ; le
  scénario BDD vérifie désormais la collision de fin de rue.
- **`outillage/generer_voiture.py`** produit le GLB de la voiture futuriste,
  avec carbone twill texturé en 1024×1024, cabine profilée et roues à 24 segments.
  Les néons utilisent le standard glTF `emissiveFactor` ; le chargeur
  `modele_gltf` marque ces primitives émissives, sans cas spécial voiture.
- **`outillage/generer_poubelle.py`** produit la poubelle et ses petits déchets,
  qui remplacent les caisses procédurales.
- **`outillage/generer_cables.py`** produit des câbles en catennaire au-dessus
  de la ruelle, avec des tubes cyan/magenta émissifs et sans collider.
- Le cube bleu de test est retiré de la scène RON ; `cube_test.gltf` reste
  utilisé isolément pour le test offscreen du pipeline glTF.
- Les vues sont des **matte paintings** de 24×12 (ratio 2:1) : deux aux extrémités
  et deux latéraux derrière les immeubles. Ils sont non éclairés (`emissif: true`)
  mais sans `lumiere` projetée, pour conserver leurs couleurs. Quatre boîtes
  `visuel: false` bloquent l'accès, y compris sur les côtés.
- **Ciel procedural HD** : grille d'étoiles plus dense, taille variable et
  anti-aliasing lié à `fwidth`, sans texture ni coût mémoire supplémentaire.
- **Garde-fous** : parsing des nouvelles options, UV, trottoir sans soulèvement
  du joueur et collisions des quatre matte paintings. Validation visuelle
  validée par l'utilisateur le 2026-12-19.

## 2026-12-19 — Direction artistique inspirée de la Switch 1

- Pour les prochains niveaux, la référence est le **style de la Nintendo Switch
  originale** : low-poly lisible, silhouettes fortes, matériaux simples et
  effets limités. Cette direction guide l'art sans imposer un budget technique
  non mesuré.
- Il s'agit d'une **direction artistique**, pas d'un portage Nintendo Switch.
  Un portage demanderait une étude séparée sur la stack Rust/wgpu/winit/Rapier/
  egui, le SDK, les entrées et les performances.

## 2026-12-19 — Low-poly, cel-shading et skinning différé

- **Low-poly par défaut** pour les prochains personnages et décors, avec des
  silhouettes lisibles et une génération scriptée quand c'est possible.
- **Cel-shading et contours** à étudier dans un jalon graphique dédié,
  inspirés de Link's Awakening Switch. Les textures plates/cartoon suivront
  cette direction ; les atlas ne seront introduits que si la performance le
  justifie.
- **Skinning squelettique reporté plus loin dans la roadmap** : M3j conserve
  les animations procédurales en pièces rigides. Le skinning ne sera repris
  que avec un besoin concret, pas par mimétisme.
- **Conséquence** : aucune modification de code immédiate ; ces choix guident
  la ROADMAP, la VISION et la planification des prochains jalons.

## 2026-12-19 — M3h-bis : conversion de la DA existante

- Ajouter **M3h-bis entre M3h et M3i** pour convertir la ruelle et les modèles
  existants à la direction low-poly/cartoon, sans renuméroter les jalons.
- Le cel-shading en paliers, les contours et les textures inspirées de
  Link's Awakening Switch seront appliqués dans ce jalon.
- Le skinning reste reporté ; M3j conserve son approche procédurale. La
  conversion graphique sera validée par tests offscreen et visuel Windows.

## 2026-12-19 — M3h-bis : cel-shading et contours post-traités

- La passe 3D écrit deux attachments couleur : la couleur finale et les
  normales encodées en `Rgba8Unorm`, avec la profondeur existante. Une passe
  plein écran compare les normales et la profondeur voisines pour dessiner
  les contours sombres avant la passe interface egui.
- Le cel-shading quantifie la luminance de l'illumination en trois paliers,
  en conservant la teinte des néons. Les matériaux émissifs restent sans
  éclairage ; le sol, les quads et les matte paintings n'ont pas de marqueur
  de contour.
- Les personnages, la voiture, la poubelle et les câbles sont recréés en
  low-poly par les scripts Python versionnés ; les textures de la ruelle
  passent à des aplats cartoon. Aucune nouvelle dépendance et aucun skinning.
- Les tests offscreen vérifient la palette limitée, les contours sombres et
  le contact au sol des personnages. Le look a été validé visuellement sur
  Windows natif le 2026-12-19.

## 2026-12-19 — M3i : personnages chibi en pièces rigides

- Les trois personnages sont recréés en **chibi de 1,2 m** : grande tête,
  corps compact, couleurs plates et low-poly. Les nœuds `torse`, `tete`,
  `bras_*` et `jambe_*` portent des pivots d'articulation pour M3j.
- `glb_utils.construire_glb` accepte une racine de nœuds optionnelle ; les
  générateurs GLB existants conservent leur format et ont été vérifiés octet
  par octet. Le chargeur Rust compose toujours les transformations, sans
  changement de pipeline.
- La hauteur et le rayon sont partagés dans `game::simulation` : colliders du
  joueur et des interlocuteurs, origine visuelle et cadrage de caméra sont
  alignés sur le nouveau format. Les bounds mondiaux vérifient pieds à `y=0`
  et hauteur de 1,2 m.

## 2026-12-19 — Rétro M3i : identité des nœuds pour M3j

- Les modèles M3i contiennent des nœuds nommés (`torse`, `tete`, `bras_*`,
  `jambe_*`), mais `modele_gltf` compose leurs transformations sans
  conserver cette identité. M3j devra adapter le chargeur et la scène pour
  animer les pièces rigides ; les matrices aplaties ne suffiront pas.

## 2026-12-19 — M3j : animation procédurale de tous les personnages

- `ModeleGltf` conserve l'arborescence (`nom`, `parent`, transformation
  locale) et le rattachement de chaque maillage à son nœud, tout en gardant
  les matrices statiques pour les modèles décoratifs.
- `game::animation` est un module pur : le joueur a marche, idle et
  orientation pilotés par la vitesse horizontale réelle après collision ;
  le PNJ et le rebelle réutilisent le même état pour leur idle.
- Les rotations sont appliquées aux transformations locales (`locale ×
  rotation`) puis composées avec les parents. Aucun shader dédié, skinning
  ou nouvelle dépendance.

## 2026-12-26 — M4a : séquence de poursuite en trois dialogues

- `Interlocuteur` accepte des `etapes` optionnelles dans le RON : position,
  rotation, répliques et drapeau `capture`. Le dialogue initial et les PNJ
  sans séquence restent compatibles.
- À la fin d'un dialogue, la simulation passe à l'étape suivante ou
  déclenche la capture. Position, rotation, collider Rapier et matrice
  visuelle sont synchronisés ; la capture fige la simulation.
- Le fondu et le changement de localisation restent à implémenter : M4a
  n'est pas encore clôturé.

## 2026-12-26 — M4a : fondu et prairie minimale

- Après la capture, `game::transition` pilote un fondu sortant de 0,8 s, un
  passage au noir de 0,2 s puis un fondu entrant de 0,8 s. Le changement de
  scène a lieu à l'opacité maximale et la simulation est figée pendant la
  transition.
- `assets/scenes/prairie.ron` est une seconde localisation minimale : sol vert,
  aucun décor visible et collisions invisibles aux bords. M4b enrichira le
  solarpunk.
- Le fondu est un overlay egui au premier plan. Le chargement RON et la
  reconstruction visuelle/physique restent à la frontière du rendu.
- Transition validée visuellement par l'utilisateur ; tests unitaires,
  Cucumber et rendus offscreen verts.

## 2026-12-26 — M4a : prairie de jour avec soleil

- `Ambiance` accepte un drapeau RON `jour`, faux par défaut pour préserver la
  nuit du cyberpunk. La prairie l'active.
- Le shader du ciel choisit entre le dégradé nocturne et un ciel bleu de jour,
  avec étoiles la nuit et soleil procédural le jour. La direction `lune_direction`
  du RON alimente le soleil et l'éclairage directionnel.
- La direction solaire de la prairie est abaissée pour rester visible avec la
  caméra orbitale. Jour et soleil sont validés visuellement par l'utilisateur.

## 2026-12-26 — M4a : astre générique pour soleil et lune

- `lune_direction` et `lune_couleur` deviennent `astre_direction` et
  `astre_couleur` dans le RON, la simulation et les shaders. Les anciens noms
  restent acceptés par alias serde pour ne pas casser les scènes existantes.
- Les uniforms internes utilisent `direction_astre` et `couleur_astre`, afin de
  couvrir aussi bien le soleil diurne que la lune nocturne.

## 2026-12-27 — M4a-bis : orientation et caméra

- L'orientation du joueur vit dans la simulation pure. Z/S suivent cette
  orientation, A/D la font tourner, et un double appui dans 300 ms active le
  déplacement latéral tant que la touche est maintenue. La détection repose sur
  les fronts d'entrée, sans temporisation winit.
- L'animation reçoit l'orientation explicitement : une rotation sur place est
  visible, tandis que la marche reste basée sur la vitesse réelle après Rapier.
- La caméra recentre son azimut derrière le personnage, avec une priorité
  manuelle d'une seconde après l'orbite souris. Ses bornes horizontales sont
  dérivées du sol RON avec une marge de 0,5 m et son planché minimal est 0,3 m.
- Aucune dépendance nouvelle ; les comportements sont couverts par des tests
  unitaires et la checklist existante reste verte.

## 2026-12-27 — M4b1 : menu et transparence alpha

- `main` commence sur `game::menu` ; le clic **Jouer** initialise la scène
  cyberpunk existante. Le diorama est procédural, sans asset externe ni
  dépendance nouvelle, et son animation reste calculable hors GPU.
- Un maillage est transparent si sa couleur de sommet ou sa texture contient
  un alpha. Le moteur dessine d'abord les opaques, puis les transparents triés
  de l'arrière vers l'avant avec `ALPHA_BLENDING` et `depth_write_enabled:
  false`. La cible de normales des transparents n'est pas écrite pour ne pas
  perturber les contours des objets opaques.
- Le dôme et ses armatures sont validés visuellement avec la prairie ronde et
  le désert environnant. Les tests offscreen vérifient le mélange alpha et
  l'animation du menu, en complément du `cargo run` validé par l'utilisateur.

## 2026-12-27 — M4b1 : disposition du menu en RON

- `menu.rs` ne contient plus que l'API du menu et l'assemblage GPU.
  `menu::geometrie` construit les données pures du décor, du rotor et du dôme.
- `assets/scenes/menu.ron` et `menu::schema` déclarent la caméra, l'ambiance,
  les primitives, le rotor et le dôme. Ce schéma est distinct de `SceneDonnees`,
  qui reste lié au joueur et à la physique.
- La génération Python/GLB n'est pas retenue pour ce diorama simple : elle
  ajouterait des assets et un chargement sans supprimer les algorithmes de
  géométrie. Les positions, dimensions et couleurs ne sont plus des magic
  numbers dans le Rust.

## 2026-12-27 — Rétro M4b1 : processus pour les décors et le visuel

- Anticiper la séparation disposition, géométrie pure et GPU pour les décors
  procéduraux. Un RON dédié convient sans physique ; Python/GLB attend un besoin
  complexe ou réutilisable concret.
- Demander un screen dès les premiers retours visuels ambigus et tester les
  pivots ainsi que l'ordre des transformations des pièces animées.
- Un effet alpha nécessite un pipeline transparent et une assertion de pixels
  offscreen, pas seulement une compilation valide du shader.

## 2026-12-27 — Palette RON partagée

- `assets/palette.ron` devient la source unique des 44 couleurs nommées utilisées
  par la ruelle, la prairie et le menu. Les valeurs RGB et RGBA inline restent
  acceptées pour préserver la compatibilité des scenes.
- `game::palette` charge la palette une fois au démarrage. Les schémas de scenes
  et de menu résolvent les noms avant de produire les données pures consommées
  par la géométrie, sans dépendance au GPU.
- La migration couvre les ambiances, les astres, les matériaux et les armatures.
  Les noms inconnus et les doublons sont des erreurs explicites, couverts par les
  tests unitaires.

## 2026-12-27 — Contrôle statique de la palette

- `outillage/verifier_palette.py` vérifie les références RON, les doublons, les
  plages de composantes et signale les couleurs inutilisées ou les valeurs
  dupliquées. Il est appelé par `outillage/verifier.sh`, sans dépendance Python
  externe.
- L'harmonie artistique reste une revue manuelle ou un usage d'un outil externe
  dédié ; le script ne prétend pas juger automatiquement les goûts.

## 2026-12-27 — Palette RON : rangement et nommage explicite

- Les 44 entrées sont regroupées en sections Commun, Cyberpunk, Prairie et Menu
  solarpunk. Les noms associent le rôle et la teinte, par exemple
  `feuillage_vert_clair`, `ecorce_brun_sombre` et `toit_tuile_argile`.
- Cette première étape ne change ni les valeurs ni la résolution à un niveau.
  Les rôles/alias vers des couleurs de base seront introduits dans une seconde
  étape avec compatibilité des références.

## 2026-12-27 — Palette RON : rôles et couleurs de base

- La palette distingue les couleurs de base (`couleurs`) des rôles/alias
  (`roles`). Un rôle pointe vers une couleur de base existante ; le résolveur
  accepte aussi directement une couleur ou une valeur inline.
- Les premiers rôles couvrent le feuillage, l’écorce, le métal, la tuile et le
  rocher. Les anciens noms restent des alias pour ne pas casser les scenes
  existantes pendant la migration.
- `verifier_palette.py` contrôle les cibles des rôles et les références, en plus
  des contrôles techniques déjà en place.

## 2026-12-27 — Palette RON : normalisation couleurs/rôles

- `couleurs` ne contient plus que 44 teintes de base ; les 47 usages
  sémantiques sont déclarés dans `roles` et pointent vers ces teintes.
- Les anciens noms restent des alias, les valeurs RGB/RGBA inline et les
  références des scenes sont compatibles ; aucune valeur visuelle n'est changée.
- Vérification complète verte : 18 TU engine, 46 TU game, 13 scénarios
  Cucumber et 10 rendus offscreen. Menu, ruelle cyberpunk et prairie validés
  visuellement par l'utilisateur.

## 2026-12-27 — Palette RON : genre grammatical des couleurs

- Les couleurs de base utilisent le masculin grammatical, par exemple
  `bleu_gris_fonce`, `gris_tres_clair` et `blanc_casse`. Les rôles conservent
  leur nom et l'accord du nom qu'ils décrivent, comme `facade_est_bleue_grise`
  ou `nuit_bleue_sombre` ; seules leurs cibles sont mises à jour.
- `blanche` devient `blanc_casse` et `grise_claire` devient `gris_tres_clair`
  pour éviter les doublons avec `blanc` et `gris_clair`. Les valeurs RGB/RGBA
  et les références des scenes restent inchangées.

## 2026-12-27 — M4b2 : quête du rebelle et indicateur néon

- Les champs RON `quete`, `requiert_quete`, `repliques_verrouillees` et
  `indicateur_quete` déclarent la logique sans test de nom d'interlocuteur dans
  le code. `Monde` conserve les identifiants acceptés dans un ensemble pur.
- Sans quête acceptée, le rebelle affiche sa réplique de verrouillage et ne
  fait avancer aucune étape. La fin du dialogue du PNJ accepte la quête et
  masque son indicateur.
- L'indicateur est une géométrie procédurale de deux cubes émissifs, sans asset
  externe ni collision. Il suit la transformation du PNJ et est masqué par
  l'état des quêtes acceptées transmis au rendu.
- Vérifié visuellement par l'utilisateur : néon, verrouillage et poursuite.
  Checklist : 18 TU engine, 49 TU game, 15 scénarios Cucumber et 11 rendus
  offscreen, tous verts.

## 2026-12-28 — M4b3 : pelouses déformables et vent CPU

- `assets/scenes/prairie.ron` déclare des zones de pelouse avec leurs dimensions,
  leur densité et leur rayon de déformation. Les capteurs Rapier sont des
  sensors non bloquants ; le contrôleur du joueur ajoute `exclude_sensors()` à
  ses requêtes pour ne pas transformer ces zones en murs.
- `game::scene::pelouse` conserve la disposition déterministe et l'état de
  déformation en Rust pur. Le vent et la déformation utilisent des matrices CPU,
  avec un maillage par amas pour rester compatible avec le renderer actuel.
- L'éclairage deux faces utilise `front_facing` uniquement pour les maillages
  d'herbe via un flag dédié ; les glTF et les autres matériaux conservent leur
  éclairage précédent. Les couleurs des zones sont distinctes de celle du sol.
- La densité ×4 (224 amas / 672 cônes) a été validée visuellement sans baisse
  de FPS soutenue observée. Un freeze isolé, non reproductible ensuite, n'a pas
  été attribué au jalon ni traité comme un bug validé.
- Checklist finale : 18 TU engine, 57 TU game, 15 scénarios Cucumber (66 steps)
  et 11 rendus offscreen, tous verts ; clippy/fmt sans avertissement.

## 2026-12-28 — Acquisition WGPU : timeout non panic

- `ContexteGraphique::rendre` intercepte `SurfaceError::Timeout` et ignore la
  frame courante au lieu de paniquer via `.expect()`. La boucle winit demande
  la frame suivante normalement. Les autres erreurs de surface restent
  explicites et ne sont pas masquées.
- Le correctif a reçu un retour utilisateur favorable pendant le test de la
  poursuite cyberpunk ; la checklist complète reste verte.

## 2026-12-28 — Benchmark CPU des pelouses

- `outillage/bench_pelouse.sh` lance un test Rust ignoré qui mesure le temps
  moyen des transformations pures pour un facteur de densité appliqué au RON
  courant. Le benchmark est headless : il ne mesure ni le GPU ni les draw calls.
- La validation du rendu et de la présentation reste obligatoire sur Windows
  natif ; les FPS moyens sous WSLg ne suffisent pas à conclure sur la charge CPU.

## 2026-12-29 — M4b4 : collecte et fin de démo

- La prairie déclare un PNJ et dix `ObjetQuete` dans le RON. La collecte avec
  `E` utilise la distance d'interaction dans `Monde`, sans collider Rapier :
  les objets sont non bloquants et leur état reste testable headless.
- Le dialogue existant conserve son mode normal pour la ruelle. Un mode de
  validation de quête distingue collecte en cours, validation disponible et
  quête terminée ; la fin du dialogue de validation demande l'écran de fin.
- Le PNJ réutilise `pnj_cyberpunk.glb` comme placeholder, mais son chemin reste
  dans le RON pour permettre un remplacement sans modifier la logique. Les
  composants sont des maillages procéduraux avec les couleurs de la palette.
- L'écran **Démo terminée** a un bouton **Retour au menu**. Le retour reconstruit
  le menu et le prochain **Jouer** recharge la ruelle, afin de rejouer la démo
  complète sans état résiduel.
- Validation visuelle complète par l'utilisateur, y compris le second
  lancement. Checklist : 18 TU engine, 59 TU game (1 benchmark ignoré), 16
  scénarios Cucumber (74 steps) et 12 rendus offscreen, tous verts.

## 2026-12-29 — Revue M4b4 : définitions et état des quêtes

- Les répliques de quête sont centralisées dans `assets/quêtes.ron`, avec leur
  identifiant, leur offre, leur progression, leur validation et leur nombre
  d'objets requis. Les scenes ne déclarent plus les répliques de quête dans le
  PNJ ; seules ses répliques ambiantes y restent.
- Les interlocuteurs utilisent `quetes: Vec<String>` pour référencer les
  définitions. `Monde` contient une `BTreeMap<String, Quete>` plutôt que des
  ensembles ambigus `ids_acceptees` et `ids_terminees`.
- `Quete` encapsule la définition, l'acceptation, la terminaison et l'ensemble
  des objets ramassés. La progression et la collecte ne sont plus des vecteurs
  globaux séparés du monde.
- Les tests unitaires, Cucumber et offscreen restent verts après le refactor.
  Le parcours complet a été validé visuellement après cette correction :
  61 TU game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et 12
  rendus offscreen.

## 2026-12-29 — Refacto A : GestionnaireQuetes et file d'événements

- `GestionnaireQuetes` contient le parsing de `assets/quêtes.ron`, la map des
  quêtes et les API d'acceptation, terminaison, collecte et progression. `Monde`
  ne conserve plus ces états directement.
- `TypeQuete` distingue `Collecte` et `Poursuite`, ce qui supprime l'usage de
  `objets_requis: 0` comme sentinelle pour la poursuite.
- `FileEvenements` utilise un `VecDeque` pur et teste la consommation FIFO.
  Les événements de capture et de fin sont consommés par `main` ; rxRust et le
  bus à abonnements restent différés jusqu'à un besoin asynchrone concret.
- Le gestionnaire est transmis lors du changement ruelle → prairie pour
  conserver les états. Chaque nouvelle partie recharge les définitions et
  réinitialise les quêtes.
- Validation visuelle complète du parcours M4b4 et d'une nouvelle partie.
  Checklist : 18 TU engine, 65 TU game (1 benchmark ignoré), 16 scénarios
  Cucumber (74 steps) et 12 rendus offscreen, tous verts.

## 2026-12-30 — Refacto D : orchestration du jeu et présentation

- `main.rs` ne contient plus que l'initialisation du logger, de `Jeu` et de la
  boucle moteur. `Jeu` possède le mode menu/partie, les pas fixes, les
  événements et la transition.
- `SessionPartie` réunit `Monde`, `Scene` et `SceneDonnees`. Le changement
  ruelle → prairie consomme l'ancien monde pour transmettre
  `GestionnaireQuetes` à la nouvelle session.
- `Presentation` regroupe la caméra de jeu, les interfaces egui, les fondus et
  l'appel au rendu. Les demandes `Jouer` et `Retour au menu` remontent à `Jeu`.
- `Menu` et `Transition` restent des modules existants : pas de
  `GestionnaireMenu` ou `GestionnaireTransition` sans besoin supplémentaire.
  Aucun bus réactif ou nouvelle dépendance n'est introduit.
- Validation visuelle du parcours complet et d'une nouvelle partie. Checklist :
  18 TU engine, 65 TU game (1 benchmark ignoré), 16 scénarios Cucumber
  (74 steps) et 12 rendus offscreen, tous verts.

## 2026-12-30 — Refacto B : GestionnaireInterlocuteurs

- `assets/interlocuteurs.ron` centralise les définitions stables des PNJ et du
  rebelle : identifiants, nom affiché, modèle, répliques, quêtes et étapes.
  Les IDs `pnj_ruelle`, `pnj_prairie` et `rebelle_ruelle` distinguent les deux
  PNJ qui partagent le nom affiché `PNJ`.
- Les scenes ne déclarent que les placements par identifiant, leur transformation
  initiale et leur indicateur. `Scene` résout les définitions pour charger les
  modèles et construire les animations.
- `GestionnaireInterlocuteurs` possède les instances, les étapes et les dialogues.
  `Monde` conserve le joueur, Rapier, les objets et les quêtes, puis synchronise
  les colliders à partir des déplacements retournés par le gestionnaire.
- `SessionPartie` transmet les deux gestionnaires lors du changement de scene :
  les définitions sont réutilisées et les placements sont réinitialisés pour la
  nouvelle scene. Le placeholder du modèle du PNJ de la prairie est inchangé.
- Aucun bus réactif ou nouvelle dépendance. Checklist après implémentation :
  18 TU engine, 68 TU game (1 benchmark ignoré), 16 scénarios Cucumber
  (74 steps) et 12 rendus offscreen, tous verts. La validation visuelle reste
  le critère de clôture du jalon.

## 2026-12-30 — Refacto B : validation visuelle

- Les dialogues, les déplacements du rebelle, la capture et la quête de la
  prairie ont été validés visuellement par l'utilisateur. Le placeholder du
  PNJ de la prairie reste identique. Checklist finale : 18 TU engine, 68 TU
  game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et 12 rendus
  offscreen, tous verts.

## 2026-12-30 — M4b7 : menu, pause et demandes de sortie

- `engine::application` ne ferme plus la fenêtre sur `Échap`. La touche devient
  un front unitaire transmis au jeu, y compris si egui consomme l'événement.
  La croix de fenêtre conserve la sortie directe.
- La callback de rendu renvoie `ActionApplication::{Continuer, Quitter}` afin
  que les boutons du menu et de l'overlay demandent une sortie sans rendre
  `engine` dépendant du jeu.
- `Jeu` sépare l'état pur `ModeJeu` des ressources GPU `Menu` et
  `SessionPartie`. En partie, `Échap` bascule la pause et réinitialise le pas
  fixe pour éviter un rattrapage après la reprise. Dans le menu principal,
  `Échap` n'a aucun effet.
- L'overlay propose **Revenir au menu** et **Quitter**. Le retour au menu
  détruit la session et recharge une partie fraîche au prochain **Jouer**.
- Validation visuelle complète par l'utilisateur. Checklist : 19 TU engine,
  71 TU game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et 12
  rendus offscreen, tous verts.

## 2026-12-30 — Refacto C : GestionnaireJoueur

- `Joueur` devient `GestionnaireJoueur` dans `simulation/joueur.rs`. Le
  `KinematicCharacterController`, le corps, le collider, l’orientation, les
  vitesses et le double-appui sont regroupés dans ce gestionnaire.
- `Monde` conserve l’unique `PhysicsWorld` Rapier, les autres corps, les
  capteurs et les façades `*_joueur` pour masquer la physique. Aucun second
  monde physique ni wrapper supplémentaire n’est introduit.
- Les tests de mouvement, collisions, téléportation et Cucumber restent
  inchangés. Déplacement, orientation, caméra et dialogues validés visuellement
  sans régression. Checklist : 19 TU engine, 71 TU game, 16 scénarios et 12
  rendus offscreen, tous verts.

## 2026-12-30 — M4b5 : traces électromagnétiques et scan de poursuite

- Deux `TracePoursuite` sont déclarées dans la ruelle aux anciennes positions du
  rebelle. Chaque étape de dialogue référence la trace nécessaire et bloque son
  avancement tant que cette trace n'a pas été analysée.
- `E` démarre un scan automatique dans la simulation pure. Le scan dure 1,8 s ;
  à son terme, il enregistre la trace dans `GestionnaireQuetes`, révèle la
  position dans l'interface et autorise le dialogue suivant. Les particules et
  l'anneau horizontal sont des maillages procéduraux animés en CPU dans `Scene`.
- Aucun nouvel asset ou dépendance GPU n'est ajouté. La flèche d'objectif reste
  différée à M4b6. Checklist verte : 19 TU engine, 78 TU game (1 benchmark
  ignoré), 16 scénarios Cucumber (82 steps) et 13 rendus offscreen. Le parcours
  complet a été validé visuellement par l'utilisateur.

## 2027-01-01 — M4b6 : journal, inventaire, récompenses et scan maintenu

- `GestionnaireInventaire` est un état pur alimenté par les événements existants :
  objets regroupés, deux monnaies et récompenses créditées une seule fois. Il est
  transmis entre les scenes et recréé avec une nouvelle partie.
- `J` et `I` ouvrent des overlays qui gèlent la simulation ; `Échap` les ferme
  avant de basculer la pause. L'inventaire utilise une grille egui de 12 × 6 slots.
- Le scan passe à 3 secondes et n'avance que pendant que `E` est maintenu ;
  relâcher met la progression en pause. Tant qu'une trace est requise, la flèche
  et les interactions du rebelle sont bloquées.
- Les indicateurs ont des décalages RON distincts pour les objets au sol et les
  personnages. Chaque objet possède son propre maillage d'indicateur : partager
  le tampon uniforme de modèle entre instances écraserait leur transformation.
- Validation visuelle complète par l'utilisateur, y compris les flèches
  simultanées et la grille d'inventaire. Checklist : 19 TU engine, 88 TU game
  (1 benchmark ignoré), 16 scénarios Cucumber (85 steps) et 15 rendus offscreen,
  tous verts.

## 2027-01-01 — M5a : chat local non bloquant

- `C` ouvre un chat à commandes locales, sans API IA ni nouvelle dépendance.
  La simulation continue pendant l'overlay, mais les interactions `E` sont
  ignorées tant qu'il est ouvert.
- Le chat analyse immédiatement une trace active et téléporte vers une trace déjà
  analysée. Le scan `E` est verrouillé au début ; son déblocage sera planifié
  dans un jalon ultérieur.

## 2027-01-01 — M5a : formulaire clavier et analyse temporisée

- Le chat est ancré en haut à droite avec un formulaire **Action → Cible →
  Soumettre** et un historique Jouteur/Assistant plus bas. La navigation utilise
  les flèches/ZQSD et `E`, sans dépendance à la souris.
- La simulation continue pendant le chat, mais le déplacement du joueur et les
  interactions `E` sont neutralisés pendant la navigation.
- L'analyse assistée réutilise le scan de 3 secondes avec une source `Assistant`
  qui avance automatiquement ; le scan `E` conserve son maintien de touche et
  reste verrouillé au début. Cette entrée révisée remplace le fonctionnement
  immédiat décrit dans l'entrée précédente.

## 2027-01-01 — M5a : navigation séparée et poursuite automatique

- Les flèches pilotent le chat pendant que ZQSD déplace le joueur ; `E` valide
  le formulaire et les interactions `E` restent ignorées pendant son ouverture.
- L'action **Poursuivre le rebelle** remplace la téléportation par un trajet
  automatique avec collisions vers la position actuelle du rebelle, à 1,5× la
  vitesse normale. Le trajet s'arrête à portée d'interaction et est annulé par
  une entrée manuelle.
- Cette entrée révisée remplace la neutralisation du déplacement et la
  téléportation vers la trace décrites dans l'entrée précédente.

## 2027-01-02 — M5a : listes progressives et réponse dynamique

- Les listes **Action** et **Cible** s'ouvrent avec les flèches ou `E`, se
  changent avec les flèches et se valident avec `E`, puis le focus avance vers
  **Soumettre**. ZQSD continue de déplacer le joueur pendant le chat.
- À la fin de l'analyse assistée, la simulation émet
  `EvenementJeu::MessageAssistant` avec les coordonnées `x/z` arrondies et la
  direction actuelle du rebelle. `Jeu` ajoute ce message à l'historique du chat ;
  le message de scan utilise également cette localisation dynamique.
- Cette entrée révise la navigation par listes simples et la réponse statique
  décrite dans les entrées précédentes, sans nouvelle dépendance.

## 2027-01-02 — M5a : robustesse clavier et poursuite vérifiée

- Les répétitions de touches sont ignorées dans le chat : maintenir `E` ou une
  flèche ne fait plus avancer le formulaire ni soumettre plusieurs commandes.
  La fermeture du chat réinitialise son formulaire sans effacer l'historique.
- La direction du message assistant est formulée par rapport à la position du
  joueur, cohérente avec le vecteur joueur → rebelle utilisé par la simulation.
  Le scan `E` conserve sa réplique RON ; seule l'analyse assistée utilise cette
  localisation dynamique.
- Le scénario Cucumber de poursuite laisse le pilote automatique arriver au
  rebelle au lieu de le téléporter, afin de vérifier le trajet avec collisions.

## 2027-01-02 — M5a : boutons contextuels et confirmation de poursuite

- Les listes Action/Cible/Soumettre sont remplacées par un bouton contextuel
  unique : `Monde::commande_chat_courante` choisit **Analyser la trace** ou
  **Poursuivre le rebelle** selon la trace courante, sans sélecteur de cible.
- Le scan assisté émet quatre messages intermédiaires aux paliers 0 %, 33 %,
  66 % et 100 %, puis la position dynamique et `ConfirmationPoursuite`. `Jeu`
  ajoute la question à l'historique et présente **Oui/Non**.
- **Oui** exécute la commande de poursuite existante avec le pilote automatique ;
  **Non** annule la confirmation et revient au bouton contextuel. L'historique
  est conservé et le scan `E` ne produit pas ces messages du chat.

## 2027-01-02 — M5a : confirmation synchronisée avec la cible

- La confirmation est purgée si la trace courante ou la scène ne correspond plus
  à la cible demandée, afin d'éviter une question obsolète après un dialogue ou
  une transition. Aucune commande n'est acceptée pendant un scan.
- **Non** annule seulement la demande en cours : le bouton **Poursuivre le
  rebelle** reste disponible pour une nouvelle action explicite. L'historique
  indique « Confirmation annulée » plutôt qu'une poursuite définitivement
  annulée.

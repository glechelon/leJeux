# leJeux

RPG 3D temps réel **style diorama toy-like**, en Rust (wgpu, winit, rapier3d).
Projet d'apprentissage : le dev découvre le 3D temps réel et wgpu.
Arc narratif : **cyberpunk → solarpunk** (voir [VISION.md](VISION.md)).

## Architecture

Deux crates, dépendance unidirectionnelle `game` → `engine` :

```mermaid
flowchart LR
    E["Entrées (clavier, souris)"] --> A["application (engine)<br/>boucle winit"]
    A --> J["jeu (game)<br/>orchestration + pas fixe"]
    J --> M["menu (game)<br/>menu.ron + diorama"]
    J --> S["session (game)<br/>Monde + scene + RON"]
    S --> V["scene (game)<br/>maillages visuels"]
    J --> P["presentation (game)<br/>caméra + egui"]
    M --> G["graphique (engine)<br/>wgpu : pipeline, textures, glTF"]
    V --> G
    P --> G
    G --> F[("Fenêtre")]
```

- **La simulation est headless et pure** : pas de GPU, testable unitairement
  et en scénarios Gherkin (cucumber).
- `main.rs` est un point d’entrée ; `jeu` orchestre, `session` possède la
  partie active et `presentation` gère la caméra et l’interface.
- **Le rendu vit à la frontière** (`engine::graphique`) : le jeu ne touche
  pas wgpu/winit directement.
- **Les scenes RON sont la source de vérité** des placements, du visuel ET de
  la physique (positions, collisions). Les définitions des PNJ et leurs
  répliques sont centralisées dans `assets/interlocuteurs.ron`.
- Le menu M4b1 combine `assets/scenes/menu.ron` pour la disposition et des géométries procédurales ; **Jouer** charge la ruelle RON.
- `assets/palette.ron` est la source unique des couleurs, organisée en
  sections Commun, Cyberpunk, Prairie et Menu solarpunk : **45 couleurs de
  base** et **50 rôles/alias** ; les scenes acceptent aussi les valeurs
  RGB/RGBA inline.
- `Monde` orchestre les interactions et expose `GestionnaireQuetes` et
  `GestionnaireInterlocuteurs` ; `Jeu` consomme `FileEvenements` pour les
  transitions et la fin de démo.
- `GestionnaireJoueur` possède le contrôleur Rapier et l’état du joueur ;
  `Monde` conserve l’unique `PhysicsWorld` et les façades de mouvement.
- Effets de bord isolés dans des modules dédiés (GPU, temps, entrées).

Détails : [ARCHITECTURE.md](ARCHITECTURE.md).

[Notice de jeu](SPECIFICATION.md) : commandes, déroulé, quêtes,
indicateurs, inventaire et modes de combat.

## Boucle de jeu (une image)

```mermaid
sequenceDiagram
    participant O as Système
    participant A as application (winit)
    participant J as jeu (game)
    participant S as session/simulation (game)
    participant P as presentation (game)
    participant G as graphique (wgpu)
    O->>A: Événement (clavier, souris)
    A->>J: image(dt, entrées)
    Note over J: accumulateur à pas fixe (60 Hz)<br/>indépendant du FPS
    J->>S: mettre_a_jour(dt) × pas fixes
    S->>S: physique.step() (rapier3d)
    J->>P: caméra, maillages et interface
    P->>G: presenter(camera, maillages)
    G->>G: passe de rendu wgpu
    G->>O: image présentée
```

La simulation avance à **pas fixe** : la vélocité du personnage ne dépend
pas du framerate. Le rendu lit l'état de la simulation, jamais l'inverse.

## Contrôles et caméra (M4a-bis)

- **Z/S** avancent ou reculent selon l'orientation du personnage.
- **A/D** tournent en tank ; un **double appui** dans 300 ms active le
  déplacement latéral tant que la touche est maintenue.
- La caméra se recentre progressivement derrière le personnage. La souris
  reste prioritaire pendant 1 seconde après une orbite manuelle, et le zoom
  reste manuel.
- Les positions de caméra sont bornées depuis les dimensions du sol RON.
- **`E`** parle, fait avancer un dialogue ou ramasse un composant à proximité.
  Le scan de trace est verrouillé au début du jeu ; son déblocage sera planifié
  ultérieurement. La quête de l'assistant affiche sa progression `n/10`, puis un
  écran de fin permet de revenir au menu.
- **`C`** ouvre le chat IA local non bloquant avec un bouton contextuel
  **Analyser la trace** ou **Poursuivre le rebelle**. `E` active le bouton,
  les flèches choisissent **Oui/Non**, ZQSD déplace le joueur. L'analyse
  assistée affiche quatre résultats intermédiaires puis demande si l'on veut
  poursuivre. Les interactions `E` du monde sont ignorées pendant l'ouverture.
- **`J`** ouvre le journal de quête et **`I`** l'inventaire. Ces overlays gèlent
  la simulation et se ferment avec leur touche ou `Échap`.

## Menu et sortie (M4b7)

- Le menu principal propose **Jouer** et **Quitter**. `Échap` n'y a aucun effet.
- En partie, `Échap` ouvre ou ferme l'overlay **Pause** ; la simulation est
  gelée pendant la pause.
- L'overlay propose **Revenir au menu** et **Quitter**. Le retour au menu
  détruit la session et réinitialise la partie.
- La croix de la fenêtre conserve la fermeture directe de l'application.

## Poursuite enrichie (M4b5)

- Deux résidus électromagnétiques en suspension marquent les anciennes positions
  du rebelle. `E` démarre un scan de 3 secondes qui avance seulement si la touche
  est maintenue ; relâcher la met en pause et une jauge affiche la progression.
- Tant qu'une trace est requise, la flèche et les interactions du rebelle sont
  verrouillées. La position n'est révélée qu'après le scan. Le parcours complet
  a été validé visuellement par l'utilisateur.

## Chat IA local (M5a)

- `C` ouvre un panneau en haut à droite avec un bouton contextuel **Analyser la
  trace** ou **Poursuivre le rebelle** et un historique Jouteur/Assistant.
- `E` active le bouton contextuel ; les flèches choisissent **Oui** ou **Non**,
  ZQSD déplace le joueur simultanément ; la souris n'est pas nécessaire.
- L'analyse assistée dure 3 secondes et affiche quatre résultats intermédiaires.
  À son terme, l'assistant donne les coordonnées `x/z` arrondies et la direction
  actuelle du rebelle, puis demande **Voulez-vous poursuivre la cible ?**. **Oui**
  lance le pilote automatique avec collisions à 1,5× la vitesse ; **Non** annule
  la confirmation. Le scan `E` reste verrouillé au début.

## Journal, inventaire et récompenses (M4b6)

- Le journal affiche les quêtes disponibles, en cours ou terminées. L'inventaire
  propose une grille de **12 × 6 slots**, avec icônes et quantités empilées.
- Une flèche verte néon apparaît au-dessus de **chaque objet non ramassé** ;
  une coche verte signale la fin d'une quête. Les indicateurs ont leur propre
  maillage afin de conserver une transformation indépendante par instance.
- La poursuite attribue **100 Kryptocoins** et la quête de l'assistant
  **100 égalíGraines**, une seule fois chacune.

## Pipeline de rendu

Le rendu wgpu transforme la scène RON et les modèles glTF en maillages GPU,
puis les dessine dans la passe 3D avec le ciel :

```mermaid
flowchart LR
    RON["Scène RON + modèles glTF"] --> M["Maillages GPU<br/>sommets, indices, UV, textures"]
    M --> P["Passe 3D wgpu<br/>couleur + normales + profondeur"]
    P --> C["Post-traitement<br/>contours"]
    C --> I["Interface egui"]
    I --> F["Fenêtre"]
```

Les shaders WGSL sont dans `crates/engine/src/graphique/pipeline.rs` pour les
maillages et `ciel.rs` pour le ciel. Chaque sommet porte une position, une
normale, une couleur et des UV. Les ressources sont transmises au shader par
quatre groupes de bindings :

| Groupe | Contenu |
|---|---|
| `0` | Matrices de vue et de projection de la caméra |
| `1` | Matrice du modèle et indicateurs d'émission/contour |
| `2` | Texture couleur et sampler |
| `3` | Ambiance : lumière ambiante, astre directionnel et jusqu'à 8 lumières ponctuelles |

Le ciel est un triangle plein écran dessiné en premier, sans écriture de
profondeur. Son shader reconstruit la direction du rayon de vue pour générer
un dégradé jour/nuit, les étoiles la nuit et un soleil procédural le jour.
L'ambiance RON `jour` choisit le régime ; `astre_direction` alimente aussi le
soleil. Les devantures utilisent
l'émission pour afficher leurs zones lumineuses sans éclairage ; les autres
maillages sont illuminés par l'ambiance et les néons.

Les maillages avec alpha sont dessinés dans un second lot, triés de l'arrière
vers l'avant, avec blending alpha et sans écriture de profondeur. Les objets
opaques conservent le pipeline initial et les contours.

## Animation procédurale (M3j)

`game::animation` est un module pur et testable headless : le joueur a une
marche proportionnée à sa vitesse réelle, un idle et une orientation fournie
par la simulation ; le PNJ et le rebelle ont le même idle. `ModeleGltf` conserve
l'arborescence des nœuds et applique des rotations locales, sans skinning,
shader dédié ou nouvelle dépendance.

Depuis M3h-bis, l'éclairage est quantifié en **trois paliers** pour le
cel-shading. La passe 3D écrit aussi les normales dans une cible dédiée ; une
passe plein écran compare les normales et la profondeur voisines pour tracer
les contours sombres avant de composer l'interface egui. Le sol, les quads et
les matte paintings sont exclus du marqueur de contour.

## Stack technique

| Techno | Rôle |
|---|---|
| Rust | langage |
| wgpu | abstraction GPU (Vulkan / D3D12 / GL selon la plateforme) |
| winit | fenêtre et entrées clavier/souris |
| rapier3d | physique : gravité, collisions, contrôleur de personnage |
| glam | maths 3D (vecteurs, matrices) |
| bytemuck | transfert des données vertex vers le GPU |
| gltf | import de modèles 3D, décodage des textures inclus |
| ron | scenes, placements et définitions de gameplay : source de vérité visuelle + physique |
| egui (+ wgpu/winit) | interface : invites, boîte de dialogue |
| anyhow | remontée des erreurs |
| cucumber | tests BDD en français (Gherkin) |

## Niveaux de tests

| Niveau | Ce qu'il vérifie | Commande |
|---|---|---|
| Tests unitaires | Logique pure headless : caméra, parsing RON/glTF, dialogue, physique | `cargo test` |
| Scénarios Gherkin | Comportement du jeu en français, pilotant la simulation réelle | `cargo test` (cucumber) |
| Rendu offscreen GPU | Rendu réel sans fenêtre : pixels attendus à l'écran (personnage, textures) | `cargo test --test rendu` |
| Vérification visuelle | Toi, en jeu sur Windows natif — aucun script ne la remplace | `cargo run` / exe Windows |

## Harnais de rendu offscreen

`HarnaisOffscreen` (`crates/engine/src/graphique/offscreen.rs`) réutilise les
pipelines du jeu, mais ne crée **ni fenêtre ni surface**. Le test fournit un
device et une queue GPU ; le harnais crée les cibles couleur, normales et
profondeur en **640×360**, ainsi que le ciel et la passe de contours.

- `rendre(...)` dessine sur fond transparent, sans ciel et avec l'ambiance par
  défaut, pour isoler un modèle ou une texture.
- `rendre_avec_ciel(...)` dessine le ciel et transmet l'ambiance de la scène.

La passe de contours écrit le résultat dans une texture RGBA8.
`copy_texture_to_buffer` copie ensuite cette texture dans un tampon lisible par le CPU (avec l'alignement de ligne
imposé par wgpu), puis la lecture du tampon mappé renvoie les pixels sous
forme de `Vec<u8>`.
Les tests de `crates/game/tests/rendu.rs` vérifient ainsi des pixels réels :
présence du personnage, poses animées, couleurs d'une texture, ciel, étoiles,
devantures, mélange alpha, animation du menu et disparition des objets de quête.

```bash
cargo test --test rendu
```

Ce harnais teste le rendu GPU sans interface graphique ; il ne remplace pas
la vérification visuelle dans le jeu.

## Scène et modèles (RON + glTF)

Les scenes et leurs définitions tiennent en **plusieurs fichiers qui se répondent** :

- **`assets/scenes/cyberpunk.ron`** — la **source de vérité des placements de
  la ruelle** : sol, murs, décor, positions, collisions, modèles et traces de
  poursuite utilisés. Les PNJ et le rebelle y sont référencés par identifiant.
  Ce fichier pilote à la fois le **visuel** et la **physique** : une position
  changée dans le
  RON déplace le modèle à l'écran ET son collider.
- **`assets/scenes/prairie.ron`** — la prairie solarpunk enrichie de M4b3/M4b4 :
  zones de pelouse denses avec cônes low-poly, vent CPU et déformation au
  passage, placement du PNJ de la quête de l'assistant et 10 composants à
  ramasser avec `E`. Les zones utilisent des capteurs Rapier non bloquants ;
  les bords du monde conservent leurs collisions invisibles.
- **`assets/interlocuteurs.ron`** — définitions des PNJ et du rebelle :
  identifiants stables, nom affiché, modèle, répliques, quêtes et étapes de
  dialogue, traces requises et répliques de position inconnue.
  `GestionnaireInterlocuteurs` charge ce fichier et résout les placements des
  scenes. Le modèle du PNJ de la prairie reste un placeholder
  à remplacer indépendamment de cette organisation.
- **`assets/quêtes.ron`** — définitions centralisées des quêtes : identifiants,
  type (`Collecte` ou `Poursuite`), répliques et progression. `GestionnaireQuetes`
  charge ce fichier et conserve les états entre les scenes ; `FileEvenements`
  transporte les notifications vers `Jeu`/scène/UI sans dépendance réactive.
- **`assets/palette.ron`** — palette partagée des couleurs nommées, chargée une
  fois par `game::palette` et résolue par les schémas de scenes et de menu.
- **`assets/scenes/menu.ron`** — disposition du menu : caméra, ambiance,
  primitives, rotor et dôme. Ce fichier est distinct des scènes physiques.
- **`assets/modeles/*.glb`** — les modèles 3D référencés par la scène. Au
  chargement, le moteur (`gltf`) compose la hiérarchie de nœuds
  (transformations), lit les matériaux (couleurs plates ou textures image)
  et les UV, puis produit des maillages GPU. Chaque primitive glTF devient
  un sous-maillage avec son matériau.

```mermaid
flowchart LR
    RON["scène RON<br/>source de vérité<br/>visuel + physique"] -->|"référence"| GLB["modèle .glb<br/>nœuds, matériaux, UV"]
    GLB -->|"parsing gltf"| M["maillages GPU (wgpu)"]
    RON -->|"positions + colliders"| P["physique (rapier3d)"]
    M --> R["rendu"]
```

Détails pratiques :

- `Sol` et `Boite` utilisent des **demi-dimensions**, les angles sont en degrés.
  Une `Pelouse` utilise des dimensions complètes pour sa zone et sa taille de
  touffe, avec `nombre_touffes` et `rayon_deformation`.
- `Ambiance` accepte `jour: true` pour le ciel de jour ; la valeur par défaut
  est `false`. La direction `astre_direction` sert aussi au soleil.
- `Sol` et `Boite` acceptent `texture: Some(...)` ; `Boite` permet aussi
  `collision: false` (trottoir visuel) ou `visuel: false` (collider invisible).
- Assets résolus **depuis l'exe** : `assets/` à côté de l'exécutable (ou
  racine du dépôt en dev/test).
- Pour placer un modèle :
  `python3 outillage/bounds_modele.py <modele.glb>` donne la boîte
  englobante mondiale et le `position.y` qui le pose au sol.
- Depuis M3i, les personnages font **1,2 m** et sont répartis en nœuds
  rigides (`torse`, `tete`, `bras_*`, `jambe_*`) avec leurs pivots pour M3j.
  Les dimensions des colliders sont partagées dans `game::simulation`.
- Les définitions d’interlocuteurs acceptent des `etapes` optionnelles dans
  `interlocuteurs.ron` pour enchaîner dialogues, déplacements et capture
  (M4a), ainsi que des quêtes. Les placements et indicateurs optionnels
  restent dans les scenes (M4b2). Les positions et rotations sont
  synchronisées avec la scène visuelle et Rapier.
- Après la capture, `game::transition` déroule le fondu et charge
  `prairie.ron` lorsque l'écran est noir ; la simulation est figée pendant
  la transition.
- Workflow asset : licence consignée → bounds calculés → référence dans le
  RON → **vérification visuelle** (itératif : script → visuel → ajustement).

## Scripts Python d'outillage

Les scripts de `outillage/` utilisent uniquement la bibliothèque standard
Python (`struct`, `zlib`, `json`, `base64`, etc.) : pas de PIL ni de dépendance
à installer. Ils sont lancés manuellement depuis la racine du dépôt, et leurs
fichiers générés sont versionnés dans `assets/` ; ils ne font pas partie du
build Cargo.

| Script | Ce qu'il fait |
|---|---|
| `generer_mire_texture.py` | Crée `assets/mire_texture.gltf` : un quad avec positions, normales, UV et indices, plus une texture PNG 8×8 à quatre couleurs intégrée en base64. Sert au test offscreen du pipeline texturé. |
| `generer_devanture.py` | Crée les trois textures grayscale 128×128 `devanture_bar.png`, `devanture_magasin.png` et `devanture_police.png`. Les icônes (chope, panier, badge) et le mini-font 5×7 sont dessinés par le script, puis le PNG est encodé avec `struct` et `zlib`. |
| `generer_ruelle.py` | Crée les textures low-poly/cartoon en Python pur : façades plates 512×512, asphalte 1024×1024, trottoir 256×256 et vues de ville 2048×1024. |
| `generer_personnages.py` | Crée `punk.glb`, `pnj_cyberpunk.glb` et `rebelle.glb` : personnages chibi low-poly de 1,2 m, en pièces rigides nommées, couleurs plates et pieds au sol. |
| `generer_voiture.py` | Crée `assets/modeles/voiture_futuriste.glb` : carrosserie low-poly, carbone plat 512×512 et néons émissifs, en Python pur. |
| `generer_poubelle.py` | Crée `assets/modeles/poubelle.glb` avec sa poubelle et ses petits déchets low-poly, en Python pur. |
| `generer_cables.py` | Crée `assets/modeles/cables.glb` : câbles low-poly en catennaire cyan, magenta et sombres, en Python pur. |
| `bounds_modele.py` | Lit un fichier glTF/GLB, transforme les bounds des accessors `POSITION` par la hiérarchie des nœuds, puis affiche les dimensions mondiales, le centre et le `position.y` pour poser le modèle au sol. |
| `verifier_palette.py` | Vérifie les références RON et les rôles, les doublons, les plages RGB/RGBA et signale les couleurs inutilisées ou les valeurs dupliquées. |
| `renommer_couleur.py` | Simule ou applique (`--appliquer`) le renommage d’une couleur de base, avec détection des doublons et mise à jour des références RON. |

Pour les devantures, le PNG reste grayscale : la couleur du RON (`couleur`)
sert de teinte, et `lumiere` crée la lumière ponctuelle associée. Après avoir
modifié un script, relance sa commande, contrôle le diff des assets et fais une
vérification visuelle.

```bash
python3 outillage/generer_mire_texture.py
python3 outillage/generer_devanture.py
python3 outillage/generer_ruelle.py
python3 outillage/generer_personnages.py
python3 outillage/generer_voiture.py
python3 outillage/generer_poubelle.py
python3 outillage/generer_cables.py
python3 outillage/bounds_modele.py assets/modeles/punk.glb
python3 outillage/verifier_palette.py
python3 outillage/renommer_couleur.py ANCIEN NOUVEAU
python3 outillage/renommer_couleur.py ANCIEN NOUVEAU --appliquer
```

## Cycle de développement

```bash
./outillage/verifier.sh          # palette + fmt + clippy (0 warning) + tests
cargo run                        # lance sous WSL (plafond FPS WSLg ~9)
./outillage/build_windows.sh     # build Windows incrémental
./outillage/deployer_windows.sh  # exe + assets vers C:\Users\guich\lejeux
./outillage/pr.sh commentaires   # lit les retours de review de la PR courante
./outillage/pr.sh resoudre       # résout les threads une fois traités
./outillage/pr.sh creer "Titre"  # push la branche + crée la PR
```

Pour la performance réelle : lancer l'exe Windows natif (60 FPS, D3D12) —
le plafond ~9 FPS sous WSLg est structurel (voir [DECISIONS.md](DECISIONS.md)).

Pour mesurer le coût CPU pur des transformations de pelouse :

```bash
./outillage/bench_pelouse.sh 1  # densité RON actuelle
./outillage/bench_pelouse.sh 4  # 4× la densité RON actuelle
```

Le benchmark est headless et n'inclut **ni GPU ni draw calls**. Il ne remplace
pas la validation visuelle et les mesures de rendu sur Windows natif.

Chaque jalon : **branche + PR**, tes retours en review sont les bienvenus
(lus via `pr.sh commentaires`, corrections sur la branche, puis
`pr.sh resoudre`).

## Documentation

| Fichier | Contenu |
|---|---|
| [VISION.md](VISION.md) | Le jeu, l'univers, le ton |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Modules, principes, frontière simulation/rendu |
| [DECISIONS.md](DECISIONS.md) | Décisions techniques datées et leur motif |
| [ROADMAP.md](ROADMAP.md) | Jalons M0 → M4+ et leurs critères de réussite |
| [AGENTS.md](AGENTS.md) | Règles de collaboration (cycle, nommage, vérifications) |

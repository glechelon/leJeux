# leJeux

RPG 3D temps réel **style diorama toy-like**, en Rust (wgpu, winit, rapier3d).
Projet d'apprentissage : le dev découvre le 3D temps réel et wgpu.
Arc narratif : **cyberpunk → solarpunk** (voir [VISION.md](VISION.md)).

## Architecture

Deux crates, dépendance unidirectionnelle `game` → `engine` :

```mermaid
flowchart LR
    E["Entrées (clavier, souris)"] --> A["application (engine)<br/>boucle winit"]
    A --> S["simulation (game)<br/>pas fixe + rapier3d<br/>headless, pure, testable"]
    S --> V["scene (game)<br/>maillages visuels"]
    V --> G["graphique (engine)<br/>wgpu : pipeline, textures, glTF"]
    A --> G
    D["Dialogues (egui)"] --> G
    G --> F[("Fenêtre")]
```

- **La simulation est headless et pure** : pas de GPU, testable unitairement
  et en scénarios Gherkin (cucumber).
- **Le rendu vit à la frontière** (`engine::graphique`) : le jeu ne touche
  pas wgpu/winit directement.
- **La scène RON est la source de vérité** du visuel ET de la physique
  (positions, collisions, modèles, répliques des PNJ).
- Effets de bord isolés dans des modules dédiés (GPU, temps, entrées).

Détails : [ARCHITECTURE.md](ARCHITECTURE.md).

## Boucle de jeu (une image)

```mermaid
sequenceDiagram
    participant O as Système
    participant A as application (winit)
    participant S as simulation (game)
    participant G as graphique (wgpu)
    O->>A: Événement (clavier, souris)
    Note over A: accumulateur à pas fixe (60 Hz)<br/>indépendant du FPS
    A->>S: mettre_a_jour(dt) × pas fixes
    S->>S: physique.step() (rapier3d)
    A->>G: rendre(camera, maillages)
    G->>G: passe de rendu wgpu
    G->>O: image présentée
```

La simulation avance à **pas fixe** : la vélocité du personnage ne dépend
pas du framerate. Le rendu lit l'état de la simulation, jamais l'inverse.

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
| ron | fichier de scène : source de vérité visuel + physique |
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

## Scène et modèles (RON + glTF)

La scène tient en **deux types de fichiers qui se répondent** :

- **`assets/scenes/cyberpunk.ron`** — la **source de vérité unique** : sol,
  murs, caisses, positions, collisions, modèles utilisés, PNJ/rebelle et
  leurs répliques. Ce fichier pilote à la fois le **visuel** et la
  **physique** : une position changée dans le RON déplace le modèle à
  l'écran ET son collider.
- **`assets/modeles/*.glb`** — les modèles 3D référencés par la scène. Au
  chargement, le moteur (`gltf`) compose la hiérarchie de nœuds
  (transformations), lit les matériaux (couleurs plates ou textures image)
  et les UV, puis produit des maillages GPU. Chaque primitive glTF devient
  un sous-maillage avec son matériau.

```mermaid
flowchart LR
    RON["cyberpunk.ron<br/>source de vérité<br/>visuel + physique"] -->|"référence"| GLB["modèle .glb<br/>nœuds, matériaux, UV"]
    GLB -->|"parsing gltf"| M["maillages GPU (wgpu)"]
    RON -->|"positions + colliders"| P["physique (rapier3d)"]
    M --> R["rendu"]
```

Détails pratiques :

- Dimensions RON en **demi-dimensions**, angles en degrés.
- Assets résolus **depuis l'exe** : `assets/` à côté de l'exécutable (ou
  racine du dépôt en dev/test).
- Pour placer un modèle :
  `python3 outillage/bounds_modele.py <modele.glb>` donne la boîte
  englobante mondiale et le `position.y` qui le pose au sol.
- Workflow asset : licence consignée → bounds calculés → référence dans le
  RON → **vérification visuelle** (itératif : script → visuel → ajustement).

## Cycle de développement

```bash
./outillage/verifier.sh          # fmt + clippy (0 warning) + tests
cargo run                        # lance sous WSL (plafond FPS WSLg ~9)
./outillage/build_windows.sh     # build Windows incrémental
./outillage/deployer_windows.sh  # exe + assets vers C:\Users\guich\lejeux
./outillage/pr.sh commentaires   # lit les retours de review de la PR courante
./outillage/pr.sh resoudre       # résout les threads une fois traités
./outillage/pr.sh creer "Titre"  # push la branche + crée la PR
```

Pour la performance réelle : lancer l'exe Windows natif (60 FPS, D3D12) —
le plafond ~9 FPS sous WSLg est structurel (voir [DECISIONS.md](DECISIONS.md)).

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

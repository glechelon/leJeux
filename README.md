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

## Ressources (assets)

| Ressource | Rôle |
|---|---|
| `assets/scenes/cyberpunk.ron` | Scène : sol, murs, caisses, modèles, PNJ/rebelle **et leurs répliques**. Source de vérité du visuel ET de la physique. |
| `assets/modeles/` | Modèles 3D glTF/GLB (ex. Cesium Milk Truck, CC-BY-4.0 — licences dans `LICENCES.md`) |
| `assets/cube_test.gltf`, `assets/mire_texture.gltf` | Assets de test (la mire est générée par `outillage/generer_mire_texture.py`) |

Points clés :

- Les dimensions RON sont des **demi-dimensions** ; les angles sont en degrés.
- Les assets sont résolus **depuis l'exe** : `assets/` à côté de l'exécutable
  (ou à la racine du dépôt en dev/test).
- Pour placer un modèle : `python3 outillage/bounds_modele.py <modele.glb>`
  donne la boîte englobante mondiale et le `position.y` qui pose le modèle
  au sol (les min/max bruts des accessors ne suffisent pas).
- Workflow asset : licence consignée → bounds calculés → intégration RON →
  **vérification visuelle** (itératif : script → visuel → ajustement).

## Cycle de développement

```bash
./outillage/verifier.sh          # fmt + clippy (0 warning) + tests
cargo run                        # lance sous WSL (plafond FPS WSLg ~9)
./outillage/build_windows.sh     # build Windows incrémental
./outillage/deployer_windows.sh  # exe + assets vers C:\Users\guich\lejeux
```

Pour la performance réelle : lancer l'exe Windows natif (60 FPS, D3D12) —
le plafond ~9 FPS sous WSLg est structurel (voir [DECISIONS.md](DECISIONS.md)).

Chaque jalon : **branche + PR**, tes retours en review sont les bienvenus.

## Documentation

| Fichier | Contenu |
|---|---|
| [VISION.md](VISION.md) | Le jeu, l'univers, le ton |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Modules, principes, frontière simulation/rendu |
| [DECISIONS.md](DECISIONS.md) | Décisions techniques datées et leur motif |
| [ROADMAP.md](ROADMAP.md) | Jalons M0 → M4+ et leurs critères de réussite |
| [AGENTS.md](AGENTS.md) | Règles de collaboration (cycle, nommage, vérifications) |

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

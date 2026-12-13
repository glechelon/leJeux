# ARCHITECTURE

## Workspace Cargo

```
crates/
├── engine/   lib — fenêtre, rendu, (plus tard : physique, audio, assets)
└── game/     bin — logique et contenu du jeu
```

- Dépendance **unidirectionnelle** : `game` → `engine`. Jamais l'inverse.
- `engine` ne connaît aucune règle du jeu ; `game` ne touche pas à wgpu/winit
  directement.
- L'`editor` n'existe pas encore : il apparaîtra quand un besoin concret
  (éditer une scène) le justifiera.

## Principes

1. **Pas d'abstraction prématurée.** Un module n'est créé que lorsqu'un jalon
   le demande. Pas d'ECS tant qu'aucun besoin concret (le nombre d'entités de
   la démo ne le justifie pas). Pas de traits génériques « au cas où ».
2. **Responsabilité claire.** Chaque module a un rôle unique et documenté
   (doc comment en tête de fichier).
3. **Rust explicite.** Structures simples, erreurs remontées avec `anyhow`
   côté moteur, pas de magie (macro, réflexion) sans justification.
4. **Dépendances à la demande.** Chaque dépendance entre au moment où elle
   est nécessaire, jamais en anticipation (voir DECISIONS.md).

## Modules actuels (M0)

| Module | Responsabilité |
|---|---|
| `engine::graphique` | Device wgpu, pipeline de rendu, maillages, depth buffer |
| `engine::camera` | Caméra orbitale : angles, bornes, matrices vue/projection |
| `engine::application` | Boucle d'événements winit, boucle de frames, entrées souris |

Ce tableau est mis à jour à chaque jalon.

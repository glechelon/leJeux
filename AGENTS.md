# AGENTS.md — Règles de collaboration

Règles impératives pour tout agent IA travaillant sur ce dépôt.

## Développement incrémental

- Un jalon à la fois. Ne développe jamais plusieurs gros systèmes en
  parallèle.
- Cycle obligatoire pour chaque étape structurante :
  1. analyser le besoin et examiner le code existant ;
  2. proposer la solution et les fichiers concernés ;
  3. expliquer les choix techniques ;
  4. **attendre la validation** avant toute modification structurante ;
  5. implémenter ;
  6. lancer tests et vérifications ;
  7. présenter les modifications et expliquer leur fonctionnement.

## Architecture

- Ne décide pas seul des choix structurants : présente-les avec leurs
  conséquences.
- Ne remplace pas une architecture existante sans validation.
- Pas d'abstraction prématurée, pas de généralisation inutile, pas d'ECS
  sans besoin concret.
- Dépendances : ajoute-les seulement au moment du besoin, justifie chaque
  ajout dans DECISIONS.md.

## Conventions de code

- **Nommage en français** (sans accents) pour tout ce qui nous appartient :
  structs, méthodes, variables, modules, champs propres. Exemples :
  `ContexteGraphique`, `demarrer`, `fenetre`, `couleur_fond`.
- Les noms hérités des API externes (`device`, `queue`, `surface`, types
  `wgpu::*`, `winit::*`) restent en anglais : les renommer créerait une
  couche de traduction avec la documentation officielle.
- **Commentaires au strict minimum** : le code doit exprimer son
  fonctionnement. Pas de commentaires narratifs ; doc courte seulement sur
  les abstractions non évidentes. Les explications pédagogiques vivent dans
  les échanges et DECISIONS.md, pas dans le code.

## Style de code

- Approche **fonctionnelle** privilégiée : fonctions pures, données en
  entrée / sortie.
- Effets de bord évités ou **isolés dans des modules dédiés et
  identifiables** (GPU, temps, entrées clavier).
- La simulation reste headless et pure ; le câblage GPU/événements vit
  à la frontière.
- **Uniformité avant cas spécial** : quand des entités partagent un besoin
  commun, une structure ou liste unique les représente ; un cas spécial
  ne se justifie que s'il est nécessaire.

## Qualité

- Rust idiomatique et lisible ; erreurs gérées proprement, pas de
  contournements qui masquent un problème.
- Tests quand ils apportent une réelle valeur.
- **Ne prétends jamais qu'une fonctionnalité fonctionne sans l'avoir
  vérifiée.** Un test non exécuté est un test échoué.
- Ne comble pas un écart avec le résultat attendu en modifiant la
  spécification.
- Vérifications systématiques après chaque changement :
  `cargo fmt`, `cargo clippy` (zéro avertissement attendu), `cargo test`.
  Couverture quand utile : `cargo llvm-cov --summary-only` — elle n'a de
  sens que sur la logique pure, pas sur le câblage GPU/événements.

## Pédagogie

- Le développeur découvre le 3D temps réel, wgpu et la physique.
- Explique chaque concept nouveau (rendu, GPU, physique) sans revenir sur
  les bases générales de la programmation.

## Documentation

- VISION.md, ARCHITECTURE.md, DECISIONS.md, ROADMAP.md restent concis et
  à jour après chaque jalon.
- Pas de documentation volumineuse sans utilité.

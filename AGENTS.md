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

## Qualité

- Rust idiomatique et lisible ; erreurs gérées proprement, pas de
  contournements qui masquent un problème.
- Tests quand ils apportent une réelle valeur.
- **Ne prétends jamais qu'une fonctionnalité fonctionne sans l'avoir
  vérifiée.** Un test non exécuté est un test échoué.
- Ne comble pas un écart avec le résultat attendu en modifiant la
  spécification.

## Pédagogie

- Le développeur découvre le 3D temps réel, wgpu et la physique.
- Explique chaque concept nouveau (rendu, GPU, physique) sans revenir sur
  les bases générales de la programmation.

## Documentation

- VISION.md, ARCHITECTURE.md, DECISIONS.md, ROADMAP.md restent concis et
  à jour après chaque jalon.
- Pas de documentation volumineuse sans utilité.

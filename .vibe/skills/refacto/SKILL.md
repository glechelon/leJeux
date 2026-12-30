---
name: refacto
description: Charge ce skill pour un refactor architecture ou organisation du projet lejeux — extraire un sous-système, séparer des définitions RON, orchestrer le jeu ou sa présentation sans changer le gameplay.
---

# Refacto — projet lejeux

## Cycle court

1. Analyser les frontières entre simulation, scènes, rendu et sous-systèmes.
2. Proposer les fichiers, identifiants, API et règles de persistance, puis
   attendre la validation avant toute modification structurante.
3. Implémenter sans changement de gameplay et sans dépendance ou bus réactif
   sans besoin concret justifié dans `DECISIONS.md`.
4. Lancer `./outillage/verifier.sh` et les tests adaptés à la logique déplacée.
5. Faire valider visuellement les parcours concernés avant de committer et
   créer ou mettre à jour la PR. Ne jamais marquer un jalon ✅ sans cette
   validation.
6. Garder `ROADMAP.md`, `ARCHITECTURE.md`, `DECISIONS.md` et `README.md` à
   jour de façon concise.

## Extractions de définitions RON

- Attribuer des identifiants stables, distincts des noms affichés, avant de
  séparer les définitions des placements.
- Migrer les tests qui accédaient aux anciens champs RON vers l'API du
  gestionnaire et les identifiants ; couvrir les IDs inconnus et dupliqués.
- Transmettre les gestionnaires dans `SessionPartie` lors des changements de
  scène, en réinitialisant les placements sans perdre les états persistants.

## Orchestration et présentation

- Extraire les vues, actions et closures egui trop longues en fonctions
  nommées dès le déplacement du code, pas seulement après la review.
- Surveiller `clippy::large_enum_variant` pour les grands états GPU/simulation
  dans une enum ; prévoir une indirection sans masquer l'avertissement.
- Relire la cohérence des noms d'API avec leur contexte (`afficher_*`,
  `presenter`) et vérifier tous les appels avant de créer la PR.
- Ne pas créer de gestionnaire supplémentaire sans responsabilité concrète.

# Checklist simulation — projet lejeux

## Séquences de dialogue et téléportation

- Déclarer les étapes dans la scène RON lorsque le contenu le permet, en
  conservant la compatibilité avec les interlocuteurs sans séquence.
- À chaque fin de dialogue, vérifier dans la simulation pure la transition
  d'étape ou la capture, puis synchroniser position, rotation, collider Rapier
  et transformation visuelle.
- Couvrir chaque étape avec un test headless ou Cucumber et ajouter un test
  offscreen après déplacement ; ne pas valider sur le seul texte affiché.
- Traiter le fondu au noir et le changement de localisation comme une étape
  distincte, avec validation avant implémentation.
- Pour une transition de scène, tester l'opacité, le changement à l'écran
  noir et le rendu de la scène suivante ; vérifier aussi le jour/la nuit et
  la position des astres avec la caméra réelle.

## Quêtes et dépendances de test

- En RON, les champs `Option` s'écrivent explicitement `Some(...)`.
- Quand un scénario dépend d'une quête ou d'un prérequis, les helpers de test
  doivent l'établir puis vérifier l'état obtenu ; ne pas laisser passer un test
  avec le prérequis absent.
- Pour un indicateur conditionnel, comparer les rendus offscreen visible et
  masqué, puis faire valider le parcours par `cargo run`.

## Entrées maintenues

- Distinguer le front d'une touche de son état maintenu pour les interactions
  comme le scan. Tester la progression, la pause à la relâche et la reprise,
  pas seulement le déclenchement initial.

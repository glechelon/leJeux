# Le Jeux — Notice de la démo

> **✅** signifie implémenté et validé ; **⬜** signifie planifié. La roadmap
> porte les jalons ; cette notice décrit l'expérience de jeu et ses comportements
> attendus.

## Présentation

La démo va du menu à la ruelle cyberpunk, puis à la prairie après la capture,
avant de se terminer avec la quête de l'assistant et un retour au menu. Le
journal, l'inventaire et les récompenses sont disponibles depuis M4b6 ; les
combats et le Chat IA font partie de M5.

## Bien démarrer

1. Lancer le jeu avec `cargo run`.
2. Dans le menu initial, cliquer sur **Jouer**.
3. Explorer la ruelle cyberpunk et approcher le PNJ pour parler avec `E`.

## Commandes

### Exploration et caméra

| Entrée | Comportement | État |
|---|---|---|
| `Z` ou `W` / flèche haut | Avancer selon l'orientation du personnage. | ✅ |
| `S` / flèche bas | Reculer. | ✅ |
| `A`/`Q` ou `D` / flèches gauche-droite | Tourner en tank. | ✅ |
| Double appui sur `A`/`D` | Déplacement latéral tant que la touche est maintenue. | ✅ |
| Clic gauche + souris | Orbiter la caméra ; le recentrage auto attend un délai après l'action manuelle. | ✅ |
| Molette | Zoomer la caméra. | ✅ |

### Dialogue et application

| Entrée | Comportement | État |
|---|---|---|
| `E` | Parler, faire avancer un dialogue, ramasser un composant ou maintenir pour analyser une trace. Le scan est verrouillé au début du jeu. | ✅ |
| `J` | Ouvrir ou fermer le journal de quête ; la simulation est gelée. | ✅ M4b6 |
| `I` | Ouvrir ou fermer l'inventaire ; la simulation est gelée. | ✅ M4b6 |
| `Échap` en partie | Fermer l'overlay ouvert, puis ouvrir ou fermer **Pause**. | ✅ M4b7 |
| `Échap` dans le menu | Aucun effet. | ✅ M4b7 |
| `F3` | Afficher ou masquer le compteur FPS. | ✅ |
| `C` | Ouvrir le chat IA local non bloquant : bouton contextuel Analyser/Poursuivre, ZQSD pour se déplacer, `E` pour valider, flèches pour Oui/Non et historique. | ✅ M5a |

### Commandes à venir

| Entrée | Comportement | État |
|---|---|---|
| `A` / `R` en combat | Matraque / contrer dans le dernier mode de combat. | ⬜ M5 |

## Déroulé de l'aventure

### Menu initial — ✅

Un diorama 3D animé dans une bulle présente le jeu. Le bouton **Jouer** lance la
ruelle cyberpunk et le personnage contrôlable ; **Quitter** ferme l'application.
`Échap` n'a aucun effet dans ce menu. En partie, il ouvre un overlay **Pause**
avec **Revenir au menu** et **Quitter**, et le referme pour reprendre.

### Ruelle cyberpunk — ✅

Environnement nocturne explorable, avec un PNJ et le rebelle.

### Quête du PNJ — ✅ M4b2

- Un point d'exclamation cyan en néon est affiché au-dessus du PNJ tant que la
  quête n'est pas acceptée.
- Le dialogue du PNJ confie la poursuite du rebelle au joueur. À sa fin, la
  quête est acceptée et le néon disparaît.
- Sans quête acceptée, le rebelle demande de parler d'abord au PNJ et ne fait
  avancer aucune étape de poursuite.

### Poursuite et capture — ✅

Après acceptation, les dialogues et téléportations du rebelle conduisent à sa
capture, puis au fondu au noir et à la prairie.

### Prairie solarpunk — ✅ M4b3

Scène de jour avec soleil, accessible après la capture. Les zones de pelouse
sont traversables : leurs capteurs détectent le joueur sans le bloquer, tandis
que les touffes low-poly bougent avec le vent et se déforment au passage.

### Quête de l'assistant — ✅ M4b4

Le PNJ de la prairie demande de ramasser **10 composants** pour reconstituer
l'« assistant autonome basique ». Après acceptation de la quête, chaque objet
peut être ramassé avec `E` à proximité ; il disparaît et le compteur `n/10`
se met à jour. La validation auprès du PNJ est refusée avant les 10 objets.
Après le dialogue de validation, un écran **Démo terminée** propose un bouton
**Retour au menu**. Un nouveau clic sur **Jouer** recharge la ruelle.

### Poursuite enrichie — ✅ M4b5

Deux résidus électromagnétiques en suspension marquent les anciennes positions
du rebelle. `E` démarre un scan de **3 secondes** : il avance uniquement quand
la touche est maintenue, se met en pause si on la relâche et affiche une jauge.
Tant qu'une trace requise n'est pas analysée, la flèche du rebelle est masquée
et ses interactions sont bloquées. Après le scan, un message révèle sa position.
Les deux analyses sont intercalées entre les fuites, puis le dialogue final
capture le joueur. Au début du jeu, le scan `E` est verrouillé : M5a fournit
l'analyse initiale par le chat local, avec une attente automatique de 3
secondes, et le déblocage de `E` sera planifié ultérieurement.

## Quêtes et indicateurs

- **✅** Le néon de quête disponible du PNJ suit sa position et disparaît après
  acceptation de la quête.
- **✅ M4b4** : le PNJ de la prairie affiche la progression `n/10` pendant la
  collecte de l'assistant.
- **✅ M4b6** : `J` ouvre le journal des quêtes ; `I` ouvre l'inventaire des
  objets ramassés. Les deux overlays gèlent la simulation.
- **✅ M4b6** : une flèche verte néon rebondissante apparaît au-dessus de chaque
  objet non ramassé ; une coche verte néon signale la fin d'une quête.

## Inventaire et récompenses

- **✅ M4b4** : la quête de la prairie conserve le nombre de composants ramassés.
- **✅ M4b6** : l'inventaire propose une grille de **12 × 6 slots**, avec des
  slots vides, une icône carrée par type d'objet et la quantité en bas à droite.
- **✅ M4b6** : deux monnaies sont distinctes — **Kryptocoin** pour le
  cyberpunk et **égaliGraine** pour le solarpunk.
- La quête cyberpunk rapporte **100 Kryptocoins**.
- La quête de la prairie rapporte **100 égalíGraines**.

## Modes de combat — ⬜ M5

1. **Chat IA local** : touche `C`, overlay non bloquant avec un bouton
   contextuel **Analyser la trace** ou **Poursuivre le rebelle**. `E` active le
   bouton, les flèches choisissent **Oui/Non**, ZQSD déplace le joueur. L'analyse
   assistée dure 3 secondes et affiche quatre résultats intermédiaires. À son
   terme, l'historique donne les coordonnées `x/z` arrondies et la direction du
   rebelle, puis demande **Voulez-vous poursuivre la cible ?**. **Oui** lance le
   pilote automatique avec collisions à 1,5× la vitesse ; **Non** annule la
   confirmation.
2. **Premier combat** : l'IA combat automatiquement contre le rebelle, avec un
   affichage tour par tour.
3. **Deuxième combat** : combat tour par tour avec les attaques **taser** et
   **matraque**.
4. **Troisième combat** : style Zelda, `A` pour la matraque et `R` pour contrer.
   Le rebelle plus fort gagne puis capture le joueur.

## Éléments à définir

- Déblocage du scan `E` après l'analyse initiale par le chat.
- Concept art des personnages pour la refonte graphique.
- Inputs et format des OST cyberpunk et solarpunk.

## Annexe — suivi de réalisation

| Fonctionnalité | État |
|---|---|
| Menu, exploration, caméra et dialogues | ✅ |
| Quête du rebelle et capture | ✅ M4b2 |
| Prairie solarpunk enrichie, vent et déformation | ✅ M4b3 |
| Quête de l'assistant, collecte et fin de démo | ✅ M4b4 |
| Poursuite enrichie | ✅ M4b5 |
| Journal, inventaire, indicateurs et récompenses | ✅ M4b6 |
| Chat IA et combats | ⬜ M5 |

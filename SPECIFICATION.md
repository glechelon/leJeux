# Specification fonctionnelle

> Notice de référence du jeu. **✅** signifie implémenté et validé ; **⬜**
> signifie planifié, mais pas encore implémenté. La roadmap porte les jalons,
> cette notice décrit les comportements attendus.

## Périmètre

La démo actuelle va du menu à la ruelle cyberpunk, puis à la prairie après la
capture. L'inventaire, les combats et le Chat IA font partie de la suite après
M4b4 ; ils ne sont pas présents dans la démo actuelle.

## Menus et scenes

| Élément | Comportement | État |
|---|---|---|
| Menu initial | Diorama 3D animé dans une bulle, avec le bouton **Jouer**. | ✅ |
| **Jouer** | Lance la ruelle cyberpunk et le personnage contrôlable. | ✅ |
| Ruelle cyberpunk | Environnement nocturne explorable, avec PNJ et rebelle. | ✅ |
| Capture | Fin de la poursuite du rebelle, fondu au noir puis changement de scene. | ✅ |
| Prairie | Scene solarpunk de jour, avec soleil, accessible après la capture. | ✅ |

## Contrôles

| Entrée | Comportement | État |
|---|---|---|
| `Z` ou `W` / flèche haut | Avancer selon l'orientation du personnage. | ✅ |
| `S` / flèche bas | Reculer. | ✅ |
| `A`/`Q` ou `D` / flèches gauche-droite | Tourner en tank. | ✅ |
| Double appui sur `A`/`D` | Déplacement latéral tant que la touche est maintenue. | ✅ |
| Clic gauche + souris | Orbiter la caméra ; le recentrage auto attend un délai après l'action manuelle. | ✅ |
| Molette | Zoomer la caméra. | ✅ |
| `E` | Parler à un interlocuteur à portée ou faire avancer le dialogue. | ✅ |
| `Échap` | Fermer l'application. | ✅ |
| `F3` | Afficher ou masquer le compteur FPS. | ✅ |
| `J` | Ouvrir le journal de quête. | ⬜ M4b6 |
| `I` | Ouvrir l'inventaire des objets ramassés. | ⬜ M4b6 |
| `C` | Ouvrir le Chat IA cyberpunk. | ⬜ M5 |
| `A` / `R` en combat | Matraque / contrer dans le dernier mode de combat. | ⬜ M5 |

## Dialogues et quêtes

### PNJ et quête de poursuite — ✅ M4b2

- Un point d'exclamation cyan en néon est affiché au-dessus du PNJ tant que la
  quête n'est pas acceptée.
- Le dialogue du PNJ confie la poursuite du rebelle au joueur. À sa fin, la
  quête est acceptée et le néon disparaît.
- Sans quête acceptée, le rebelle demande de parler d'abord au PNJ et ne fait
  avancer aucune étape de poursuite.
- Après acceptation, les dialogues et téléportations du rebelle conduisent à sa
  capture, puis au fondu et à la prairie.

### Poursuite enrichie — ⬜ M4b5

Entre les téléportations, le joueur devra trouver une trace, l'analyser,
récupérer la position du rebelle, lui parler puis le voir s'enfuir. Les phases
d'analyse et de récupération de position seront intercalées avec la séquence
existante.

## Indicateurs, journal et inventaire

- **✅** Le néon de quête disponible du PNJ suit sa position et disparaît après
  acceptation de la quête.
- **⬜ M4b6** : `J` ouvre le journal des quêtes ; `I` ouvre l'inventaire des
  objets ramassés.
- **⬜ M4b6** : une flèche verte en néon rebondissante indique l'objectif de
  quête ; une coche verte en néon signale sa fin.
- **⬜ M4b6** : deux monnaies sont distinctes — **Kryptocoin** pour le
  cyberpunk et **égaliGraine** pour le solarpunk. La quête cyberpunk rapporte
  **100 Kryptocoins** ; la récompense de la prairie sera en égalíGraines, avec
  une quantité restant à définir.

## Modes de combat — ⬜ M5

1. **Chat IA** : touche `C`, avec des menus déroulants pour analyser une cible
   ou aller à une position révélée par l'analyse.
2. **Premier combat** : l'IA combat automatiquement contre le rebelle, avec un
   affichage tour par tour.
3. **Deuxième combat** : combat tour par tour avec les attaques **taser** et
   **matraque**.
4. **Troisième combat** : style Zelda, `A` pour la matraque et `R` pour contrer.
   Le rebelle plus fort gagne puis capture le joueur.

## Éléments à définir

- Concept art des personnages pour la refonte graphique.
- Inputs et format des OST cyberpunk et solarpunk.
- Quantité d'égaliGraines récompensée dans la prairie.

# ARCHITECTURE

## Workspace Cargo

```
crates/
├── engine/   lib — fenêtre, rendu, entrées, (plus tard : physique, audio, assets)
└── game/     lib + bin — simulation, scène et logique du jeu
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

## Frontière simulation / rendu (M2)

La simulation (`game::simulation`) vit sans GPU : un `Monde` headless avance
par pas de temps fixes (1/60 s) à partir d'entrées abstraites (`Entrees`),
et expose des positions. Le rendu (`game::scene`) construit des maillages
wgpu et lit ces positions. La boucle (`game::jeu`) coordonne le câblage :
entrées clavier → simulation → positions → rendu. `main` se limite à
l'initialisation. C'est ce qui permet les
TU, les scénarios cucumber et le rendu offscreen sans fenêtre.

Les dimensions communes du personnage (1,2 m, rayon 0,3 m) sont définies
dans `game::simulation` pour aligner le modèle, les colliders et la caméra.
`GestionnaireJoueur` (`simulation/joueur.rs`) possède le corps, le collider,
le `KinematicCharacterController`, l’orientation et les états de mouvement.
`Monde` conserve l’unique `PhysicsWorld`, les autres corps et les façades
`*_joueur` pour masquer Rapier ; il appelle `physique.step()` et gère les
capteurs et les interactions globales.
L'animation procédurale vit dans `game::animation`, module pur ; `game::scene`
compose les rotations locales des nœuds à la frontière visuelle. Les séquences
de dialogue peuvent déplacer les interlocuteurs : la simulation expose leurs
positions et rotations, synchronisées avec la scène et les colliders (M4a).
`game::transition` est une machine à états pure pour le fondu et le changement
de scène ; `Jeu` recharge le RON et reconstruit la scène à l'opacité maximale.
`Jeu` affiche d'abord `game::menu` via `game::presentation`, puis le clic
**Jouer** initialise la ruelle dans `game::session`. Son état pur `ModeJeu`
sépare menu, partie et pause des ressources GPU. En partie, `Échap` gèle la
simulation et le pas fixe ; l'overlay permet de revenir au menu en détruisant
la session ou de quitter. `engine::application` transmet `Échap` au jeu et
exécute `ActionApplication::Quitter` ; la croix conserve la sortie directe.
`assets/scenes/menu.ron` décrit sa disposition via `menu::schema` ;
`menu::geometrie` construit les données pures et `menu.rs` assemble les ressources GPU.
`assets/palette.ron` est chargé une fois par `game::palette` ; les schémas
résolvent les 45 couleurs de base, les 50 rôles/alias ou les valeurs inline
avant de produire les données pures partagées.
Les maillages avec alpha sont dessinés après les opaques, triés de l'arrière
vers l'avant, avec blending et sans écriture de profondeur (M4b1).
Les définitions de quête et leurs répliques sont centralisées dans
`assets/quêtes.ron`. `GestionnaireQuetes` charge ce fichier et expose les API
d’acceptation, terminaison, collecte et progression. Il conserve les états entre
les scenes et est réinitialisé à une nouvelle partie. `TypeQuete` distingue
collecte et poursuite ; `Quete` porte l’état de chaque quête. `Monde` orchestre
les interactions et expose le gestionnaire en lecture, sans délégations passives.
Une `FileEvenements` (`VecDeque`) est consommée par `Jeu` pour les transitions
et la fin de démo. `Scene` reçoit les
identifiants des quêtes acceptées pour afficher ou masquer les indicateurs néon.
La collecte avec `E` reste dans la simulation pure, sans collider.
`GestionnaireInventaire` conserve les objets regroupés, les soldes de monnaies et
les récompenses déjà créditées ; il est alimenté par les événements de simulation
et transmis entre les scenes avec les autres gestionnaires. `Jeu` possède un
overlay pur `Aucun`, `Journal`, `Inventaire` ou `Chat`. Le journal et
l'inventaire gèlent la simulation ; le chat la laisse avancer, avec ZQSD pour
se déplacer et les flèches pour naviguer, tandis que les interactions `E` sont
ignorées pendant son ouverture. `Échap` ferme l'overlay avant de
basculer la pause.
Les définitions des interlocuteurs sont centralisées dans
`assets/interlocuteurs.ron`. `GestionnaireInterlocuteurs` charge ce fichier,
résout les placements des scenes par identifiant et conserve les instances,
les étapes et les dialogues. `Monde` délègue ces opérations au gestionnaire ;
il conserve le gestionnaire du joueur, Rapier, les objets et la synchronisation des colliders.
`SessionPartie` transmet les gestionnaires entre les scenes.
Les traces de poursuite sont déclarées dans `assets/scenes/cyberpunk.ron` et
les étapes du rebelle référencent la trace à analyser. `Monde` avance le scan de
3 secondes en temps fixe uniquement quand `E` est maintenu ; relâcher la touche
met la progression en pause. Tant qu'une trace est requise, la flèche et les
interactions du rebelle sont bloquées. À la fin, le scan enregistre la trace
dans `GestionnaireQuetes` et révèle sa position. `Scene` dessine les particules
et l'anneau en CPU, sans modifier la simulation pure. Le scan `E` est verrouillé
au début ; M5a expose au chat local un bouton contextuel **Analyser la trace**
ou **Poursuivre le rebelle**, activé avec `E`. L'analyse assistée dure 3
secondes et émet quatre messages intermédiaires. À son terme, la simulation
émet la position dynamique du rebelle puis `ConfirmationPoursuite` ; `Jeu`
ajoute ces messages à l'historique et présente **Oui/Non**. **Oui** utilise le
contrôleur Rapier pour marcher vers la position actuelle du rebelle à 1,5× la
vitesse, avec annulation manuelle, sans nouvelle dépendance.
`assets/scenes/prairie.ron` déclare aussi des zones de pelouse. Leurs capteurs
Rapier sont non bloquants et le contrôleur du joueur les exclut de ses requêtes
de mouvement. `Monde` expose les zones actives ; `game::scene::pelouse` calcule
en CPU la disposition, le vent et la déformation des touffes, tandis que
`game::scene` assemble un maillage par amas. L'éclairage deux faces est limité
aux herbes via un flag de maillage, sans modifier les autres matériaux (M4b3).
Les indicateurs de quête sont déclarés dans les scenes RON avec des décalages
distincts pour les personnages et les objets au sol. La simulation expose les
objectifs et leurs index ; `Scene` assemble une flèche ou une coche par objectif.
Chaque objet possède son propre maillage d'indicateur : partager le tampon
uniforme de modèle entre instances écraserait leur transformation.

## Modules actuels

| Module | Responsabilité |
|---|---|
| `engine::graphique` | Device wgpu, pipelines opaque/transparent, maillages (u16/u32), depth buffer, harnais de rendu offscreen |
| `engine::graphique::contours` | Cibles couleur/normales/profondeur et passe de post-traitement des contours (M3h-bis) |
| `engine::graphique::ciel` | Ciel de fond : triangle plein écran, dégradé jour/nuit, étoiles et soleil procédural (M3g/M4a) |
| `engine::graphique::lumiere` | Ambiance lumineuse : ambiant, astre directionnel, lumières ponctuelles (uniformes GPU) |
| `engine::graphique::texture` | Images RGBA, chargement PNG custom, groupes de texture + sampler (M3d/M3g) |
| `engine::graphique::interface` | Interface 2D egui en espace écran : passe de rendu UI par-dessus la 3D, routage des événements (M3c) |
| `engine::graphique::modele_gltf` | Chargement glTF → arborescence de nœuds, maillages + matrices + emission des matériaux (le format de fichier ne sort pas d'ici) |
| `engine::camera` | Caméra orbitale : angles, recentrage automatique, priorité souris, bornes monde et matrices vue/projection |
| `engine::application` | Boucle winit, frames, entrées clavier/souris et demandes de sortie |
| `engine::pas_fixe` | Accumulateur de temps réel : nombre de pas de simulation à exécuter par image (dt réel plafonné transmis par la boucle) |
| `game::animation` | Animation procédurale pure en pièces rigides : marche, idle et orientation explicite pour le joueur, testable headless |
| `game::palette` | Chargement de `assets/palette.ron` et résolution des couleurs RGB/RGBA, rôles/alias ou valeurs inline |
| `game::jeu` | Orchestration menu/partie/pause, pas fixe, événements, transitions et sorties |
| `game::session` | Session active : `Monde`, `Scene`, données RON et changement de scène avec persistance des quêtes |
| `game::presentation` | Caméra, interfaces egui, journal, inventaire 12×6, chat local non bloquant, overlay de pause, fondus et actions de rendu |
| `game::menu` | Disposition RON, géométries pures et assemblage GPU du menu |
| `game::menu::schema` | Parsing et validation de `assets/scenes/menu.ron` |
| `game::menu::geometrie` | Primitives et construction pure du décor, du rotor et du dôme |
| `game::simulation` | Monde physique Rapier, gravité, collisions, dialogues, commandes de chat et orchestration des sous-systèmes |
| `game::simulation::joueur` | `GestionnaireJoueur` : corps, collider, contrôleur Rapier, orientation, mouvement et pilote automatique de poursuite |
| `game::simulation::gestions` | `GestionnaireQuetes` : parsing RON, types de quêtes, états et API de progression |
| `game::simulation::inventaire` | `GestionnaireInventaire` : objets regroupés, monnaies et récompenses créditées une fois |
| `game::simulation::interlocuteurs` | `GestionnaireInterlocuteurs` : définitions RON, placements, instances, étapes et dialogues |
| `game::simulation::evenements` | `EvenementJeu` et `FileEvenements` (`VecDeque`) pour la communication avec `Jeu`/scène/UI |
| `game::simulation::schema` | Définition déclarative des scenes, placements d’interlocuteurs, objets, traces, indicateurs et zones de pelouse |
| `game::simulation::quete` | État encapsulé de chaque quête et objectifs positionnés pour les indicateurs |
| `game::scene` | Maillages visuels, modèles glTF, surfaces texturées, pelouse, objets de quête, traces et scan lumineux, indicateurs néon |
| `game::scene::pelouse` | Disposition déterministe, état de déformation et transformations CPU des touffes |
| `game::scene::transformation` | Trajet et balayages verticaux purs du scan de poursuite |
| `game::scene::vent` | Calcul pur de l'oscillation du vent |
| `game::transition` | Machine à états pure pour le fondu, le noir et le changement de scène (M4a) |
| `assets/` | Fichiers de ressources (glTF, textures PNG générées par scripts dans `outillage/`), hors crates |

Ce tableau est mis à jour à chaque jalon.

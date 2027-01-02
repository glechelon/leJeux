# ROADMAP

Jalons incrémentaux. Un jalon est terminé quand son **critère de réussite**
est vérifié en conditions réelles, pas quand le code existe.

## M0 — Fenêtre et contexte graphique ✅ *(terminé 2026-12-13)*
Ouvrir une fenêtre winit, initialiser wgpu, afficher une clear color animée.
**Critère :** `cargo run` affiche la fenêtre sous WSL2, fond qui change de
couleur, fermeture propre (Échap/croix), logs propres. Verdict backend GPU
consigné dans DECISIONS.md. **Vérifié en conditions réelles** (affichage
WSLg validé après redémarrage du compositeur).

## M1 — Premier rendu 3D + caméra ✅ *(terminé 2026-12-13)*
Pipeline de rendu (shaders WGSL, vertex/index/uniform buffers, depth
buffer), cube + sol avec ombrage Lambert, caméra orbitale (glam) pilotée à
la souris. **Vérifié en conditions réelles :** scène 3D navigable, orbite
clic-gauche, zoom molette, 4 tests unitaires caméra verts.

## M2 — Personnage contrôlable + collisions ✅ *(terminé 2026-12-13)*
Personnage simple, contrôles clavier, collisions via `rapier3d` (première
dépendance physique, justifiée à ce stade). Frontière **simulation / rendu**
(simulation headless testable) et BDD `cucumber` : premiers scénarios
Gherkin sur le déplacement et les collisions.
**Critère :** déplacement fluide, collisions crédibles avec le sol et
quelques obstacles ; scénarios Gherkin verts.
**Vérifié en conditions réelles :** déplacement ZQSD/flèches, gravité,
collisions mur et caisses, caméra qui suit le personnage, visuel aligné
sur la physique. Suite de tests : 8 TU, 3 scénarios cucumber en français,
1 test de rendu offscreen — tous verts, clippy/fmt sans avertissement.

## M3 — Scène cyberpunk + PNJ *(découpé en sous-jalons)*

### M3a — Import glTF ✅ *(terminé 2026-12-13)*
Dépendance `gltf`, chargement d'un modèle simple, conversion vers le format
de maillage du moteur, affichage dans le pipeline actuel.
**Critère :** un modèle glTF s'affiche correctement, test de rendu offscreen.
**Vérifié en conditions réelles :** cube bleu glTF affiché avec ombrage
cohérent (visuel seul — les colliders des modèles viendront avec le fichier
de scène en M3b). Suite : 11 TU, 2 rendus offscreen, 3 scénarios cucumber.

### M3b — Scène cyberpunk explorable ✅ *(terminé 2026-12-13)*
Premier environnement : immeubles simples, ruelle, éclairage travaillé.
Mix géométrie procédurale et modèles glTF. La scène physique reste la source
de vérité des collisions — elle passe d'une const Rust à un fichier de scène
RON dans `assets/scenes/` (validation du principe actée, format détaillé au
démarrage du jalon).
**Critère :** zone parcourable à pied, cohérence visuelle, collisions
crédibles — vérifié en conditions réelles.
**Vérifié en conditions réelles :** ruelle bordée d'immeubles, caisses,
cube glTF avec collision, mur de référence nommé au nord — visuel et
physique alignés. Suite : 7 TU engine, 6 TU game (dont 2 parsing RON),
2 rendus offscreen, 3 scénarios cucumber — tous verts, clippy/fmt sans
avertissement. Temps de compilation optimisé au passage (`cargo test`
incrémental ~45 s → 4 s).

### M3c — L'Assistant + contact avec le rebel ✅ *(terminé 2026-12-14)*
Le système de dialogue du jeu est l'Assistant (chat diégétique, VISION.md) :
interaction (touche E à proximité d'un point d'intérêt ou du rebel), boîte de
texte dans l'écran, messages de l'Assistant qui guident le joueur. Le rebel
est présent dans la scène mais ne dialogue pas encore : l'Assistant commente.
PNJ et décor en géométrie simple colorée : l'objectif est la mécanique
d'interaction et de dialogue, pas le look.
**Critère :** interaction déclenchée et message de l'Assistant affiché en
jeu, scénario Gherkin vert.
**Vérifié en conditions réelles :** intégration egui (passe UI séparée),
invite de proximité près du rebelle — la touche E et les répliques du
dialogue sont livrées au M3e. Scénarios Gherkin verts (proximité seule). Au passage : boucle de simulation passée à pas fixe
avec accumulateur (la vélocité ne dépend plus du FPS, compteur F3 ajouté) —
découvert en constatant un ralentissement réel sous 60 FPS (lavapipe).
Suite : 11 TU engine, 8 TU game, 5 scénarios cucumber, 2 rendus offscreen —
tous verts, clippy/fmt sans avertissement.

### M3d — Modèles détaillés + matériaux ✅ *(terminé 2026-12-18)*
Support des vrais modèles glTF : UV dans le vertex buffer, sampler + texture
dans le pipeline WGSL, décodage d'image pour les textures référencées.
Affichage correct des `base_color_factor` par matériau (multiplication avec
la texture). Sources d'assets : modèles stylisés gratuits (Kenney,
Quaternius…) pour valider le pipeline, puis **production custom scriptée**
(scripts Python versionnés dans `outillage/`, sans dépendance externe) — modèle
itératif : script → vérification visuelle utilisateur → ajustement.
**Critère :** un modèle multi-matériaux non cubique (ex. un PNJ ou une
lampe) s'affiche fidèlement, test de rendu offscreen.
**Vérifié en conditions réelles :** le pipeline est prouvé par test de
rendu offscreen (mire texture 4 couleurs générée par script versionné) et
visuellement par l'intégration du **Cesium Milk Truck** (4 matériaux, 2
texturés, CC-BY-4.0 — attribution dans `assets/modeles/LICENCES.md`) dans
la ruelle cyberpunk : textures fidèlement affichées sur tous les
sous-maillages, hiérarchie de nœuds respectée, roues au sol. Suite : 12 TU
engine, 8 TU game, 5 scénarios cucumber, 3 rendus offscreen — tous verts,
clippy/fmt sans avertissement. Aucune nouvelle dépendance (gltf décode
déjà les images).

### M3e — PNJ dialoguant ✅ *(terminé 2026-12-18)*
Un PNJ présent dans la ruelle, interaction E, **ses propres répliques**
(pas seulement l'Assistant qui commente). Le système de dialogue existant
(M3c) s'étend : répliques du PNJ, enchaînement de messages.
**Critère :** conversation avec le PNJ visible en jeu + scénario Gherkin
vert.
**Vérifié en conditions réelles :** dialogue complet avec le PNJ **et le
rebelle** (système unifié « interlocuteurs », répliques dans le RON) :
touche E en front unitaire, invite cadre coloré à proximité, boîte de
dialogue avec cadre, fond semi-transparent et texte vif. La correction de
la ligne M3c a été faite au passage (l'invite de proximité seule y était
décrite comme un dialogue complet). Suite : 12 TU engine, 12 TU game,
10 scénarios cucumber, 3 rendus offscreen — tous verts, clippy/fmt sans
avertissement.

### M3f — Personnage et PNJ texturés ✅ *(terminé 2026-12-19)*
Modèles glTF pour le joueur et les PNJ (remplacent les cubes
orange/rouges). Pipeline M3d déjà en place.
**Critère :** personnages à l'écran, tests de rendu offscreen verts.
**Vérifié en conditions réelles :** modèles **Punk** (joueur),
**pnj_cyberpunk** (PNJ) et **rebelle** (Suit), packs Quaternius **CC0**,
couleurs plates par matériau (look validé). Contact au sol verrouillé
par tests (pieds joueur −0,004 m, PNJ y=0). Posture statique
(skinning non supporté — voir M3j). Livré via PR #1, avec refactors de
review : schéma unifié `InterlocuteurScene`, renommage Personnage →
Joueur, suppression du cas spécial rebelle.

### M3g — Ambiance nuit cyberpunk ✅ *(terminé 2026-12-19)*
Ciel étoilé (pipeline plein écran procédural), néons émetteurs, éclairage
nocturne coloré (lumières déclarées dans le RON). Le **bloom** (halo des
néons, post-traitement) est **différé** : à planifier en jalon dédié.
**Critère :** nuit étoilée avec néons visibles, vérifié visuellement.
**Vérifié en conditions réelles :** nuit étoilée au-dessus de la ruelle et
trois **devantures de magasins** émissives texturées — **bar** (chope de
bière), **magasin** (panier), **police** (badge de sheriff), icône + texte
pixel 5×7 générés par `outillage/generer_devanture.py` — avec leurs
lumières colorées projetées au sol. Look validé visuellement par
l'utilisateur. Suite : 12 TU engine, 16 TU game, 10 scénarios cucumber,
4 rendus offscreen (dont ciel + devantures) — tous verts, clippy/fmt sans
avertissement. Dépendance `image` ajoutée à `engine` (déjà via `gltf`).

### M3h — Ruelle complète et totalement texturée ✅ *(terminé 2026-12-19)*
Passe obligée avant M4. La ruelle cyberpunk comprend :
- Immeubles de tailles variées, quatre façades HD et gratte-cieux en
  arrière-plan.
- Trottoir texturé à ras du sol, **sans collider**.
- Quatre matte paintings de ville avec collisions invisibles sur les
  quatre côtés.
- Textures custom scriptées HD sur façades, asphalte et trottoir.
- Voiture futuriste carbone avec néons, poubelle avec déchets et câbles
  lumineux au-dessus de la ruelle.
**Critère :** la ruelle cyberpunk complète est parcourable et **totalement
texturée** : PNJ, dialogues, ambiance nocturne, devantures et vues de rue
crédibles.
**Vérifié en conditions réelles :** look validé visuellement par
l'utilisateur, collisions des matte paintings testées. Suite : 13 TU
engine, 20 TU game, 10 scénarios cucumber et 5 rendus offscreen — tous
verts, clippy/fmt sans avertissement.

### M3h-bis — Conversion DA low-poly / cel-shading ✅ *(terminé 2026-12-19)*
Jalon intermédiaire avant M3i pour convertir l'existant à la nouvelle
direction artistique, sans renuméroter les jalons suivants.
- Définir la palette et les références visuelles inspirées de Link's Awakening
  Switch.
- Adapter les décors et modèles existants en low-poly/cartoon.
- Ajouter le cel-shading en paliers et les contours au pipeline wgpu.
- Conserver le skinning plus loin dans la roadmap ; M3j reste procédural.
**Critère :** ruelle existante convertie visuellement, tests offscreen verts et
validation visuelle sur Windows natif.
**Vérifié en conditions réelles :** look validé visuellement par
l'utilisateur sur Windows natif. Suite : 14 TU engine, 20 TU game, 10
scénarios cucumber et 5 rendus offscreen — tous verts, clippy/fmt sans
avertissement.

### M3i — Personnages chibi ✅ *(terminé 2026-12-19)*
Remplacer les modèles actuels par des personnages **chibi** (proportions
type Zelda : grande tête, corps compact), cohérents avec l'esthétique
diorama toy-like de VISION.md. Production **custom scriptée** (scripts
Python versionnés dans `outillage/`, sans dépendance externe), avec les
membres en **nœuds séparés** pour préparer l'animation de M3j.
**Critère :** joueur et PNJ chibi à l'écran, contact au sol vérifié,
visuel validé.
**Vérifié en conditions réelles :** trois modèles chibi de **1,2 m** avec
nœuds rigides `torse`, `tete`, `bras_*` et `jambe_*`, colliders et caméra
alignés. Look validé visuellement par l'utilisateur. Suite : 14 TU engine,
20 TU game, 10 scénarios cucumber et 5 rendus offscreen — tous verts,
clippy/fmt sans avertissement.

### M3j — Animations personnages ✅ *(terminé 2026-12-19)*
Approche validée : **pas de skinning** (décision consignée dans
DECISIONS.md). Modèles chibi en pièces rigides (nœuds séparés),
animation **procédurale** en Rust pour tous les personnages : marche, idle
et orientation pour le joueur, idle pour le PNJ et le rebelle. Logique
d'animation testable headless.
**Critère :** le joueur se déplace avec une animation de marche visible
et un idle au repos, vérifié visuellement.
**Vérifié en conditions réelles :** marche et orientation du joueur, idle du
joueur, du PNJ et du rebelle validés visuellement par l'utilisateur. Le
chargeur conserve l'arborescence des nœuds et applique les rotations locales.
Suite : 15 TU engine, 25 TU game, 10 scénarios cucumber et 6 rendus
offscreen — tous verts, clippy/fmt sans avertissement.

## M4 — Capture, transition + scène solarpunk

### M4a — Capture et transition ✅ *(terminé 2026-12-26)*
Scénario simple validé : le dialogue avec le rebelle mène à la **capture
du joueur** → **fondu au noir** → **changement de localisation**.
S'appuie sur l'existant (dialogue M3e, scènes chargées depuis le RON).
**Critère :** enchaînement dialogue → capture → fondu → nouvelle scène
visible en jeu.
**Vérifié en conditions réelles :** trois dialogues dans la ruelle avec deux
déplacements du rebelle, capture, fondu et arrivée dans la **prairie
minimale de jour avec soleil** validés visuellement par l'utilisateur. La
prairie est volontairement vide visuellement, avec collisions invisibles aux
bords ; M4b enrichira le solarpunk. Suite : 15 TU engine, 32 TU game, 11
scénarios cucumber et 8 rendus offscreen — tous verts, clippy/fmt sans
avertissement.

### M4a-bis — Contrôles tank/strafe et caméra ✅ *(terminé 2026-12-27)*
Après M4a, avant M4b :
- Z/S avancent ou reculent relativement au personnage ; A/D tournent en tank
  à l'appui simple.
- Un double tap sur A/D active temporairement le strafing latéral.
- La caméra se replace automatiquement derrière le personnage, tout en
  conservant l'orbite souris et le zoom manuels.
- La position de la caméra est bornée à l'intérieur du monde.
- Le culling des faces arrière et la lisibilité globale du décor restent dans
  un jalon visuel dédié.
**Critère :** contrôles et caméra validés visuellement, tests unitaires,
Cucumber et offscreen verts.
**Vérifié en conditions réelles :** contrôles tank/latéral, orientation
visuelle, recentrage caméra avec orbite/zoom souris et limites monde validés
par l'utilisateur. Suite : 18 TU engine, 36 TU game, 11 scénarios cucumber
(51 steps) et 8 rendus offscreen — tous verts, clippy/fmt sans avertissement.

## Refactor transversal — Palette RON ✅ *(terminé 2026-12-27)*

Centraliser les couleurs des scenes et du menu dans `assets/palette.ron`, avec un
chargeur et un résolveur partagés. Les valeurs RGB/RGBA inline restent acceptées.
**Critère :** les 44 couleurs de base et 47 rôles sont nommés, les références
sont résolues sans erreur, les tests et la vérification visuelle ne montrent
aucune régression.
**Vérifié en conditions réelles :** menu, ruelle cyberpunk et prairie validés
visuellement par l'utilisateur. Suite : 18 TU engine, 46 TU game, 13 scénarios
Cucumber et 10 rendus offscreen — tous verts, clippy/fmt sans avertissement.
Le contrôle statique `outillage/verifier_palette.py` est intégré à la checklist.

## Refactor transversal — Organisation de la palette ✅ *(terminé 2026-12-27)*

- **Temps 1 ✅** : ranger les entrées par biome/type et associer rôle et teinte
  dans leur nom, sans changer la résolution. Rendu validé visuellement.
- **Temps 2 ✅** : ajouter des rôles/alias vers des couleurs de base, avec
  compatibilité des références et vérification à deux niveaux. Rendu validé
  visuellement. Suite : 18 TU engine, 46 TU game, 13 scénarios Cucumber et 10
  rendus offscreen — tous verts.
- **Temps 3 ✅** : normaliser les noms en 44 couleurs de base et 47 rôles,
  en conservant les anciennes références comme alias et les valeurs visuelles.
  Menu, ruelle et prairie validés visuellement. Suite : 18 TU engine, 46 TU
  game, 13 scénarios Cucumber et 10 rendus offscreen — tous verts.

### M4b — Démo solarpunk de bout en bout ⬜
Jalon global regroupant quatre sous-jalons incrémentaux, cohérents avec
l'arc cyberpunk → solarpunk de VISION.md.

#### M4b1 — Menu de jeu ✅ *(terminé 2026-12-27)*
Créer le point d'entrée du jeu : scène 3D animée avec un bouton **Jouer** en
relief au centre. Diorama d'une maison dans une prairie avec champ, éolienne
et panneaux solaires, le tout dans une bulle de verre avec un décor
environnant. La disposition est déclarée dans `assets/scenes/menu.ron`.
Le bouton lance la scène cyberpunk existante.
**Critère :** le diorama est animé, le bouton lance le jeu et le rendu est
validé visuellement.
**Vérifié en conditions réelles :** menu initial avec prairie ronde, dôme
transparent à armatures bleues, désert environnant, éolienne animée et bouton
**Jouer** lançant la ruelle, validés par l'utilisateur. Suite : 18 TU engine,
40 TU game, 13 scénarios Cucumber et 10 rendus offscreen — tous verts,
clippy/fmt sans avertissement.

#### M4b2 — Quête de poursuite du rebelle ✅ *(terminé 2026-12-27)*
Le PNJ confie au joueur la quête de poursuite du rebelle. Ajouter au-dessus
de lui un indicateur de quête disponible (point d'exclamation en néon).
**Critère :** le PNJ donne la quête, le néon est visible au-dessus de lui et
le dialogue de poursuite reste cohérent avec M4a.
**Vérifié en conditions réelles :** le néon cyan est visible au-dessus du PNJ,
le rebelle renvoie vers le PNJ sans quête, l'indicateur disparaît après
l'acceptation et la séquence de capture reste fonctionnelle. Suite : 18 TU
engine, 49 TU game, 15 scénarios Cucumber (66 steps) et 11 rendus offscreen —
tous verts, clippy/fmt sans avertissement.

#### M4b3 — Prairie solarpunk enrichie ✅ *(terminé 2026-12-28)*
Enrichir la prairie issue de M4a en environnement solarpunk explorable :
zones de pelouse denses, touffes low-poly avec vent doux et déformation au
passage, sans bloquer le joueur.
**Critère :** la prairie est explorable, les zones sont traversables et leur
animation au vent et au passage est visible.
**Vérifié en conditions réelles :** collisions traversables depuis l'extérieur,
vent et déformation validés visuellement, puis densité ×4 testée avec 224
amas / 672 cônes sans baisse de FPS soutenue observée. Checklist : 18 TU
engine, 57 TU game, 15 scénarios Cucumber (66 steps) et 11 rendus offscreen —
tous verts, clippy/fmt sans avertissement.

#### M4b4 — Quête de l'assistant et fin de démo ✅ *(terminé 2026-12-29)*
Ajouter dans la prairie un PNJ qui demande de ramasser 10 objets pour
reconstituer l'« assistant autonome basique ». Implémenter la collecte, la
validation auprès du PNJ, la fin de la démo et le retour au menu.
**Critère :** les 10 objets sont ramassables, la quête se valide auprès du
PNJ et la démo se termine par un retour au menu.
**Vérifié en conditions réelles :** collecte avec `E`, compteur `n/10`,
validation après les 10 objets, écran **Démo terminée**, retour au menu et
second lancement depuis la ruelle validés par l'utilisateur. Checklist : 18 TU
engine, 61 TU game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et
12 rendus offscreen — tous verts, clippy/fmt sans avertissement.

**Critère global M4b :** la démo complète de 5-10 minutes est jouable de bout
en bout : menu → quête du rebelle → capture → prairie enrichie → quête des
10 objets → validation du PNJ → retour au menu. Contrôles, quêtes, collisions
et rendu validés visuellement ; tests unitaires, Cucumber et offscreen verts
pour chaque sous-jalon.

## Refactor transversal — Architecture des sous-systèmes ⬜

### Refacto A — GestionnaireQuetes et événements ✅ *(terminé 2026-12-29)*
La gestion des quêtes est extraite de `Monde` sans changement de gameplay.
`GestionnaireQuetes` charge le RON et expose les API d’état, avec persistance
entre la ruelle et la prairie et réinitialisation à une nouvelle partie.
`TypeQuete` distingue collecte et poursuite ; `FileEvenements` (`VecDeque`)
remonte les événements vers `Jeu`/scène/UI sans dépendance réactive.
**Vérifié en conditions réelles :** parcours M4b4 complet et nouvelle partie
validés visuellement. Checklist : 18 TU engine, 65 TU game (1 benchmark ignoré),
16 scénarios Cucumber (74 steps) et 12 rendus offscreen — tous verts.

### Refacto B — GestionnaireInterlocuteurs ✅ *(terminé 2026-12-30)*
Séparer les définitions des PNJ de leurs placements dans les scenes, avec des
références par identifiant et une API dédiée pour `Monde`. Les définitions,
les répliques et les étapes sont dans `assets/interlocuteurs.ron` ;
`GestionnaireInterlocuteurs` conserve les instances et les dialogues, tandis
que `Monde` garde la physique Rapier et synchronise les colliders. Le
placeholder du modèle du PNJ de la prairie est conservé.
**Critère :** les dialogues, les déplacements du rebelle, la capture et la
quête de la prairie restent fonctionnels ; les identifiants inconnus sont
refusés et le parcours visuel est validé.
**Vérifié en conditions réelles :** dialogues, déplacements du rebelle,
capture et quête de la prairie validés visuellement. Checklist : 18 TU engine,
68 TU game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et 12
rendus offscreen — tous verts.

### Refacto C — GestionnaireJoueur ✅ *(terminé 2026-12-30)*
`GestionnaireJoueur` dans `simulation/joueur.rs` possède le corps, le collider,
le `KinematicCharacterController`, l’orientation et les états de mouvement.
`Monde` conserve l’unique `PhysicsWorld`, les autres corps et les façades
`*_joueur` pour masquer Rapier, sans wrapper supplémentaire.
**Critère :** frontières avec la physique Rapier clarifiées et tests de
mouvement conservés sans adaptation.
**Vérifié en conditions réelles :** déplacement tank/strafe, orientation,
caméra et téléportations de dialogue validés sans régression. Checklist :
19 TU engine, 71 TU game (1 benchmark ignoré), 16 scénarios Cucumber
(74 steps) et 12 rendus offscreen, tous verts.

### Refacto D — Orchestration du jeu et présentation ✅ *(terminé 2026-12-30)*
`main.rs` devient un point d’entrée. `Jeu` coordonne le mode menu/partie, les
pas fixes et les événements ; `SessionPartie` réunit `Monde`, `Scene` et les
données RON ; `Presentation` gère la caméra, l’interface et le rendu.
`Menu` et `Transition` restent des modules existants, sans gestionnaire
supplémentaire.
**Critère :** parcours menu → ruelle → prairie → fin → menu validé visuellement,
checklist complète verte et absence de régression de gameplay.
**Vérifié en conditions réelles :** parcours complet et nouvelle partie validés
visuellement. Checklist : 18 TU engine, 65 TU game (1 benchmark ignoré),
16 scénarios Cucumber (74 steps) et 12 rendus offscreen — tous verts.

### Choix différés
- Bus d’événements avec abonnements et rxRust ne sont pas retenus pour Refacto
  A. Les réévaluer seulement si des flux asynchrones concrets apparaissent
  (IA, audio, réseau), avec justification de la dépendance dans `DECISIONS.md`.

## Suite après M4b4

### M4b5 — Poursuite du rebelle enrichie ✅ *(terminé 2026-12-30)*
Intercaler deux traces électromagnétiques entre les téléportations : particules
en suspension aux anciennes positions du rebelle, scan automatique avec `E` et
anneau horizontal de haut en bas, puis position révélée avant de lui parler et
le voir s'enfuir. La capture existe toujours à la fin.
**Critère :** chaque phase d'analyse et de récupération de position est jouable
et cohérente avec la capture existante.
**Vérifié en conditions réelles :** parcours des deux traces, scans, positions
révélées, fuites et capture validés visuellement par l'utilisateur. Checklist :
19 TU engine, 78 TU game (1 benchmark ignoré), 16 scénarios Cucumber (82 steps)
et 13 rendus offscreen, tous verts. Le scan est renforcé en M4b6 : 3 secondes,
maintien de `E`, pause à la relâche et verrou des interactions du rebelle.

### M4b6 — Journal, inventaire et récompenses ✅ *(terminé 2027-01-01)*
- `J` ouvre le journal de quête ; `I` ouvre l'inventaire dans une grille de
  12 × 6 slots, avec icônes, empilements et quantités. Les overlays gèlent la
  simulation et se ferment avec leur touche ou `Échap`.
- Le scan dure 3 secondes et avance uniquement quand `E` est maintenu ; relâcher
  met la progression en pause et une jauge l'affiche. Tant qu'une trace est
  requise, la flèche et les interactions du rebelle sont verrouillées.
- Une flèche verte néon rebondissante apparaît au-dessus de chaque objet non
  ramassé ; une coche verte signale la fin d'une quête.
- Kryptocoin pour le cyberpunk et égalíGraine pour le solarpunk. Les deux
  quêtes attribuent **100** de leur monnaie respective.
**Critère :** les deux interfaces sont utilisables, les indicateurs suivent
l'état des quêtes et les récompenses sont créditées dans la bonne monnaie.
**Vérifié en conditions réelles :** parcours complet, scan avec pause et reprise,
verrou du rebelle, flèches simultanées au-dessus des objets, grille d’inventaire,
journal et récompenses validés visuellement par l'utilisateur. Checklist : 19 TU
engine, 88 TU game (1 benchmark ignoré), 16 scénarios Cucumber (85 steps) et 15
rendus offscreen, tous verts.

### M4b7 — Menu et sortie ✅ *(terminé 2026-12-30)*
- Ajouter un bouton **Quitter** dans le menu principal.
- Remplacer la fermeture directe du jeu par `Échap` en jeu par un menu en
  overlay proposant **Revenir au menu** et **Quitter**.
**Critère :** le menu principal permet de quitter proprement, `Échap` ouvre
l'overlay en jeu, et les deux actions de l'overlay sont utilisables et validées
visuellement. Le retour au menu ne conserve aucun état résiduel de la partie.
**Vérifié en conditions réelles :** boutons du menu, overlay et reprise avec
`Échap`, retour au menu et sorties validés visuellement. `Échap` n'a aucun effet
dans le menu principal ; la croix conserve la sortie directe. Checklist : 19 TU
engine, 71 TU game (1 benchmark ignoré), 16 scénarios Cucumber (74 steps) et 12
rendus offscreen, tous verts.

## Prochain jalon : M5 — Chat IA cyberpunk et combats ⬜

M5 est prioritaire avant les jalons M6. Les interactions avec `E` restent
disponibles comme mécanique alternative ; le scan `E` est verrouillé au début
et son déblocage sera planifié ultérieurement.

### M5a — Chat IA ✅ *(terminé 2027-01-02)*
- Touche `C`, avec un bouton contextuel **Analyser la trace** ou **Poursuivre
  le rebelle** selon la trace courante, et un historique Jouteur/Assistant.
- Navigation clavier sans souris : `E` active le bouton contextuel ; les
  **flèches** choisissent **Oui** ou **Non** dans la confirmation. **ZQSD**
  déplace le joueur pendant que le chat est ouvert. Le panneau est ancré en haut
  à droite.
- Overlay **non bloquant** : la simulation et le déplacement ZQSD continuent ;
  les interactions `E` sont ignorées pendant l'ouverture du chat.
- L'analyse assistée dure **3 secondes** et affiche quatre résultats
  intermédiaires dans l'historique. À son terme, l'assistant donne les
  coordonnées `x/z` arrondies et la direction du rebelle, puis demande **Oui/Non**
  pour poursuivre. **Oui** lance le pilote automatique avec collisions à
  **1,5× la vitesse** ; **Non** annule la confirmation. Le scan `E` reste
  verrouillé au début.
**Dépendance :** dialogues et scènes cyberpunk existants.
**Critère :** le chat est utilisable au clavier en jeu, la simulation continue
pendant son ouverture et ses commandes sont validées visuellement.
**Vérifié en conditions réelles :** bouton contextuel, messages intermédiaires,
position dynamique, confirmation Oui/Non et pilote automatique validés visuellement
par l'utilisateur. Checklist : 19 TU engine, 113 TU game (1 benchmark ignoré),
18 scénarios Cucumber (103 steps) et 15 rendus offscreen, tous verts.

### M5b — Premier combat de l'IA ⬜
- L'IA combat automatiquement contre le rebelle, avec un affichage tour par
  tour.
**Dépendance :** M5a.
**Critère :** le premier combat est jouable de bout en bout.

### M5c — Deuxième combat ⬜
- Combat tour par tour avec les attaques taser et matraque.
**Dépendance :** M5b.
**Critère :** les deux attaques et les tours de jeu sont utilisables et validés
visuellement.

### M5d — Troisième combat et capture ⬜
- Style Zelda : `A` pour la matraque et `R` pour contrer ; le rebelle plus fort
  gagne puis capture le joueur.
- La capture et le fondu marquent la fin du chapitre cyberpunk. L'arrivée
  solarpunk sera reliée en M6C3, sans ajouter une seconde capture.
**Dépendance :** M5c.
**Critère :** le troisième combat, la capture et le fondu sont jouables et
validés visuellement.

**Critère global M5 :** les quatre étapes sont jouables de bout en bout, les
commandes sont validées visuellement et les interactions `E` restent
accessibles, avec le scan débloqué ultérieurement.

## M6 — Open world, ouverture et solarpunk ⬜

### M6a — Menu-planète ⬜
- Transformer le diorama en petite planète avec le côté solarpunk actuel d'un
  côté et un côté cyberpunk de l'autre : deux tiers de gratte-ciels, néons et
  voiture volante.
- Ajouter des animations périodiques en plus de l'idle : bourrasque qui
  accélère l'éolienne et fait repousser de l'herbe ; néons et spots lumineux
  côté cyberpunk.
**Critère :** les deux faces et leurs animations périodiques sont visibles et
validées visuellement, sans régression de l'idle existant.

### M6b — Ciel cartoon et astres ⬜
- Ciel bleu vif et cartoon au-dessus de la prairie.
- Soleil et lune en forme de roue crantée, cohérents avec la DA des deux
  territoires.
**Critère :** les rendus offscreen sont verts et le ciel des scènes est validé
visuellement.

### M6C1 — Ouverture cyberpunk ⬜
- Faire débuter le jeu dans l'appartement du personnage, puis le faire passer
  par le commissariat avant la ruelle.
**Dépendance :** transitions et scènes existantes.
**Critère :** le parcours appartement → commissariat → ruelle est jouable et
validé visuellement, sans régression des contrôles ou des dialogues.

### M6C2 — Installer le village solarpunk ⬜
- Désert parsemé de bulles solarpunk, avec la prairie actuelle intégrée à l'une
  d'elles.
- Village de 5 ou 6 maisons, chacune avec son champ.
**Dépendance :** ce jalon doit être terminé avant M6C3.
**Critère :** le village, les maisons, les champs et la prairie dans sa bulle
sont explorables et validés visuellement ; collisions et transitions sont
testées.

### M6C3 — Réveil après capture dans le village ⬜
- Adapter la transition pour faire se réveiller le joueur dans une maison du
  village, et non directement dans la prairie.
**Dépendances :** M5d pour la capture et M6C2 pour le village installé.
**Critère :** capture → fondu → réveil dans une maison → sortie vers le village
ou la prairie est jouable et validé visuellement, sans deuxième capture.

## Directions graphique pour la suite

- **Low-poly par défaut** : privilégier la génération de modèles low-poly pour
  les prochains personnages et décors.
- **Cel-shading et contours** : les appliquer dans M3h-bis pour les paliers de
  lumière et les contours, inspirés de Link's Awakening Switch.
- **Skinning** : reporter le skinning squelettique après les animations
  procédurales actuelles, et le planifier plus loin seulement avec un besoin
  concret.
- **Textures** : appliquer dans M3h-bis des textures plates et cartoon inspirées
  de Link's Awakening Switch ; utiliser des atlas seulement si un besoin de
  performance apparaît.

## Au-delà (non planifié en détail)
- Refonte des modèles personnages après concept art fourni par l'utilisateur.
- OST cyberpunk et solarpunk (`kira`) ; format et inputs à définir.
- Décor interactif enrichi, puis éditeur de scènes (`egui`) si et quand le
  besoin devient concret.

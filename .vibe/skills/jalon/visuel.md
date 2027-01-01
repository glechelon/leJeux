# Checklist visuelle — projet lejeux

## Jalons visuels et décor

- Après tout déplacement de décor, de quad ou de collision, mettre à jour les
  caméras/tests offscreen et les tests de collision associés.
- Pour une conversion visuelle complète, proposer un jalon intermédiaire dédié
  plutôt que d'étendre le jalon en cours sans validation intermédiaire.
- Pour un décor procédural ou un menu, séparer dès le départ la disposition
  (RON dédié si elle n'a pas de physique), la géométrie pure, les
  transformations pures dans un module dédié et l'assemblage GPU ; éviter les
  magic numbers dans un module unique.
- Demander un screen à l'utilisateur dès les premiers retours visuels ambigus,
  au lieu de deviner les corrections.

## Décors déformables et performance

- Pour une végétation traversable mais réactive, utiliser des capteurs Rapier
  non bloquants et exclure les sensors des requêtes de mouvement du joueur.
  Tester l'entrée dans la zone depuis l'extérieur et la sortie, pas seulement
  le départ depuis son intérieur.
- Limiter les flags de shader ou d'éclairage deux faces aux maillages concernés ;
  revérifier les autres rendus offscreen après toute modification du pipeline.
- Un maillage par transformation animée augmente aussi les draw calls. Pour
  tester la densité, utiliser `./outillage/bench_pelouse.sh <facteur>` pour le
  CPU pur, puis faire valider le rendu sur Windows natif. Ne pas conclure à
  partir des FPS moyens sous WSLg.

## Post-traitement et cibles multiples

- Si la passe 3D utilise plusieurs attachments couleur (couleur + normales),
  tous les pipelines dessinés dans cette passe, **ciel compris**, doivent
  déclarer les mêmes cibles et formats.
- Une passe de post-traitement ne lit pas et n'écrit pas la même texture
  couleur : produire la 3D dans une cible hors écran, puis composer dans une
  cible finale distincte. Adapter le harnais offscreen en conséquence.
- Vérifier les pixels des paliers et des contours, pas seulement la compilation
  des shaders.
- Un alpha de sommet ou de texture ne suffit pas : utiliser un pipeline
  transparent avec blending, tri arrière vers avant et profondeur en lecture
  seule, puis vérifier le mélange par un rendu offscreen.

## Palette RON

- Privilégier le masculin grammatical pour les noms autonomes des couleurs de
  base (`bleu_gris_fonce`, `gris_clair`) ; les rôles décrivent un usage et
  conservent l'accord du nom qu'ils décrivent (`facade_est_bleue_grise`).
- Avant un renommage, vérifier que la cible n'existe ni comme couleur ni comme
  rôle. Utiliser `outillage/renommer_couleur.py` : simulation par défaut,
  `--appliquer` pour écrire.
- Conserver les valeurs RGB/RGBA, mettre à jour les cibles de rôles et les
  références RON directes, sans renommer les rôles. Vérifier ensuite les
  compteurs de la documentation.

## Assets externes (modèles, textures)

- Licence toujours consignée (`assets/modeles/LICENCES.md` ou équivalent).
- Bounds **mondiaux** calculés après transformations de nœuds avec
  `outillage/bounds_modele.py` — les min/max bruts des accessors ne
  suffisent pas (erreur de placement du camion au M3d).
- Vérification visuelle utilisateur obligatoire avant de marquer ✅.
- Si des modèles externes sont remplacés, inclure licences, bounds et
  validation visuelle dans le périmètre, y compris lors d'une génération
  déléguée à un agent.
- Pour des pièces rigides, vérifier aussi les **noms des nœuds** : le
  chargeur Rust peut aplatir les transformations et perdre leur identité,
  ce qui bloquera l'animation procédurale.
- Si la hauteur d'un personnage change, centraliser les dimensions dans
  `game::simulation` et aligner modèle, colliders, caméra et tests.

## Animation de pièces rigides

- Conserver les noms, parents et transformations locales des nœuds ; tester
  la hiérarchie et le rendu d'une pose, pas seulement la compilation.
- Piloter la marche par la vitesse horizontale réelle après collision et
  conserver un état d'animation par personnage dans la scène.
- Ajouter un test headless de poussée contre un obstacle : la vitesse
  horizontale doit être quasi nulle.
- Pour un rotor ou une pièce animée, tester les pivots et l'ordre des
  transformations, pas seulement le mouvement global du maillage.

## Instances et interfaces visuelles

- Si plusieurs instances partagent un maillage avec une transformation de
  modèle propre, utiliser des tampons uniformes indépendants ou des offsets
  dynamiques. Vérifier les pixels des instances simultanées, pas seulement le
  nombre de maillages.
- Dans une grille egui, appeler explicitement `end_row()` à chaque fin de
  ligne ; `num_columns` ne suffit pas.

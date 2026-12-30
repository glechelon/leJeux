---
name: jalon
description: Charge ce skill pour tout travail sur un jalon du projet lejeux — démarrer, implémenter, vérifier ou clôturer un jalon (M0, M1, M2…). Encadre le cycle de développement complet exigé par AGENTS.md.
---

# Cycle de jalon — projet lejeux

## Cycle obligatoire (règle AGENTS.md, non négociable)

1. Identifier le prochain jalon dans `ROADMAP.md` et confirmer s'il est
   ambigu, puis analyser le besoin et examiner le code existant.
2. Proposer la solution et les fichiers concernés.
3. Expliquer les choix techniques (pédagogie wgpu/physique pour le dev).
4. **Attendre la validation** avant toute modification structurante.
5. Implémenter.
6. Vérifier (checklist ci-dessous).
7. Présenter les modifications, attendre la **vérification visuelle** de
   l'utilisateur (`cargo run`), puis committe.

Ne jamais prétendre qu'une fonctionnalité fonctionne sans l'avoir vérifiée.
Un test non exécuté est un test échoué. Ne pas modifier la spécification
pour combler un écart.

## Vérifications avant clôture (toutes obligatoires)

Un script exécute la checklist complète et rend un verdict :

```
./outillage/verifier.sh     # palette + fmt + clippy (0 avertissement exigé) + cargo test
./outillage/commit.sh       # commit au format imposé (titre + corps optionnel)
```

- `cargo run` reste à faire **et à faire vérifier visuellement par
  l'utilisateur** : aucun script ne le remplace.
- Avant commit, vérifier qu'aucun code de débogage temporaire ne reste
  (`eprintln` de sonde, `dbg!`, assert placé pour un diagnostic).
- Stage explicitement les fichiers du jalon avec `git add <fichiers>`, puis
  vérifier `git diff --cached --name-only`. `commit.sh` ne stage plus rien et
  ne doit jamais être utilisé avec `git add -A`.
- Les longues compilations (cross-compile, première passe complète) sont
  lancées par l'utilisateur dans son terminal : les processus
  d'arrière-plan sont refusés par la politique de session, et les
  commandes agent sont plafonnées à 5 min. Donner la commande exacte.
- Le diagnostic d'affichage/perf commence par la skill `environnement` :
  web d'abord (le symptôme est souvent connu de WSL2/WSLg/Mesa), gdb en
  dernier recours.
- Les choix structurants (nouvelle dépendance, architecture) se discutent
  AVANT, pas dans le commit.

## Refactos d'orchestration et de présentation

- Extraire les vues, actions et closures egui trop longues en fonctions
  nommées dès le déplacement du code, pas seulement après la review.
- Surveiller `clippy::large_enum_variant` pour les grands états GPU/simulation
  dans une enum ; prévoir une indirection sans masquer l'avertissement.
- Relire la cohérence des noms d'API avec leur contexte (`afficher_*`,
  `presenter`) et vérifier tous les appels avant de créer la PR.

## Extractions de définitions RON

- Attribuer des identifiants stables, distincts des noms affichés, avant de
  séparer les définitions des placements.
- Migrer les tests qui accédaient aux anciens champs RON vers l'API du
  gestionnaire et les identifiants ; couvrir les IDs inconnus et dupliqués.
- Transmettre les gestionnaires dans `SessionPartie` lors des changements de
  scène, en réinitialisant les placements sans perdre les états persistants.

## Jalons visuels et décor

- Après tout déplacement de décor, de quad ou de collision, mettre à jour les
  caméras/tests offscreen et les tests de collision associés.
- Pour une conversion visuelle complète, proposer un jalon intermédiaire dédié
  plutôt que d'étendre le jalon en cours sans validation intermédiaire.
- Pour un décor procédural ou un menu, séparer dès le départ la disposition
  (RON dédié si elle n'a pas de physique), la géométrie pure et l'assemblage
  GPU ; éviter les magic numbers dans un module unique.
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

## Workflow PR (depuis M3f)

- Chaque jalon : branche de feature depuis `main`, commits, puis
  `outillage/pr.sh creer "Titre"` (push + création de PR).
- Retours de review : `outillage/pr.sh commentaires` pour les lire,
  corrections sur la branche, push (la PR se met à jour).
- `outillage/pr.sh resoudre` résout les threads une fois traités.
- Après merge : `git checkout main && git pull` pour resynchroniser.

## Documentation à mettre à jour à chaque jalon

- `ROADMAP.md` : jalon marqué ✅ seulement après vérification visuelle réelle.
- `ARCHITECTURE.md` : tableau des modules, frontière simulation/rendu.
- `DECISIONS.md` : une entrée datée par décision structurante (jamais de
  réécriture de l'historique).
- `README.md` : **vérifier qu'il reste à jour** (architecture, workflow PR,
  outillage, système de ressources) à chaque jalon.
- Rester concis : pas de documentation volumineuse sans utilité.

## Rétrospective de clôture

En fin de jalon (après validation visuelle et merge), proposer à
l'utilisateur une **rétrospective courte** : enseignements tirés, skills à
créer/mettre à jour, outillage à script, permissions suffisantes. Ne rien
modifier soi-même sans validation. Si l'utilisateur tape `/retro`, charger
le skill `retro` pour une rétrospective structurée à la demande.

## Commit

Format imposé — stage d'abord les fichiers explicitement avec
`git add <fichiers>` et vérifie `git diff --cached --name-only`, puis utiliser
`./outillage/commit.sh "Titre" ["Corps"]`, qui produit exactement :

```
<titre> [<corps>]

Generated by Mistral Vibe.
Co-Authored-By: Mistral Vibe <vibe@mistral.ai>
```

Un jalon = un commit (plus des commits de refactor intermédiaires si besoin).
Un commit de jalon liste ce qui a été livré, testé et vérifié.

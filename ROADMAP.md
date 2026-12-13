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

## M3 — Scène cyberpunk + PNJ
Premier environnement explorable, chargement glTF (assets), un ou deux PNJ
avec dialogue minimal.
**Critère :** la démo des étapes 1-5 de VISION.md tient debout dans la zone
cyberpunk.

## M4 — Transition + scène solarpunk
Zone de transition, second environnement, continuité d'expérience.
**Critère :** la démo complète de 5-10 minutes est parcourable de bout en
bout.

## Au-delà (non planifié en détail)
Audio (`kira`), décor interactif enrichi, puis éditeur de scènes (`egui`)
si et quand le besoin devient concret.

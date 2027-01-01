# language: fr
Fonctionnalité: Quête de l'assistant
  Le PNJ de la prairie confie une collecte de dix composants. Après leur
  ramassage avec E, la validation auprès du PNJ termine la démo.

  Scénario: Ramasser les composants puis valider la quête
    Étant donné un personnage dans la prairie
    Quand il accepte la quête du PNJ de la prairie
    Alors la quête de l'assistant est acceptée
    Quand il ramasse tous les composants
    Alors les 10 composants sont ramassés
    Quand il se téléporte à côté du PNJ
    Et il appuie sur E 3 fois
    Alors l'écran de fin est affiché
    Et le joueur possède 100 égalíGraines

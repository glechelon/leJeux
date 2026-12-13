# language: fr
Fonctionnalité: Déplacement du personnage
  Le personnage se déplace au clavier dans un monde soumis à la
  gravité, dont les obstacles bloquent le passage.

  Scénario: Avancer vers le nord
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 1 seconde
    Alors il s'est déplacé d'au moins 1 mètre vers le nord
    Et il reste au sol

  Scénario: Le mur bloque le passage
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 3 secondes
    Alors il s'est arrêté devant le mur

  Scénario: Relâcher les touches interrompt le déplacement
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 1 seconde
    Et il relâche toutes les touches pendant 1 seconde
    Alors il ne bouge presque plus

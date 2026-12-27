# language: fr
Fonctionnalité: Déplacement du personnage
  Le personnage se déplace au clavier dans un monde soumis à la
  gravité, dont les obstacles bloquent le passage.

  Scénario: Avancer vers le nord
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 1 seconde
    Alors il s'est déplacé d'au moins 1 mètre vers le nord
    Et il reste au sol

  Scénario: La fin de la rue bloque le passage
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 5 secondes
    Alors il s'est arrêté avant la fin de la rue

  Scénario: Relâcher les touches interrompt le déplacement
    Étant donné un personnage au point de départ
    Quand il maintient la touche avancer pendant 1 seconde
    Et il relâche toutes les touches pendant 1 seconde
    Alors il ne bouge presque plus

  Scénario: Tourner sur place avec la touche gauche
    Étant donné un personnage au point de départ
    Quand il maintient la touche gauche pendant 0.5 seconde
    Alors il a tourné sur place

  Scénario: Double appui à gauche pour se déplacer latéralement
    Étant donné un personnage au point de départ
    Quand il fait un double appui à gauche
    Alors il s'est déplacé latéralement sans tourner

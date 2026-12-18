# language: fr
Fonctionnalité: Contact avec le rebelle
  Le rebelle est posté dans la ruelle. À portée de lui, l'Assistant
  propose au joueur de communiquer ; hors de portée, la proposition
  disparaît.

  Scénario: S'approcher du rebelle déclenche la proposition
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Alors l'Assistant lui propose de communiquer

  Scénario: S'éloigner du rebelle retire la proposition
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Et il s'éloigne du rebelle
    Alors l'Assistant ne lui propose plus de communiquer

  Scénario: E ouvre la conversation avec le rebelle
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Et il appuie sur E
    Alors la réplique « Tu veux du travail ? Reste à ma portée. » s'affiche

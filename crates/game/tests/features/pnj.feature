# language: fr
Fonctionnalité: Dialogue avec le PNJ
  Le PNJ de la ruelle dialogue avec le joueur : à portée, E ouvre la
  conversation, E fait défiler les répliques, s'éloigner la ferme.

  Scénario: S'approcher du PNJ propose de parler
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du PNJ
    Alors le PNJ est à portée de conversation

  Scénario: E ouvre la conversation avec la première réplique
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du PNJ
    Et il appuie sur E
    Alors la réplique « Bienvenue dans la ruelle, nouveau. » s'affiche

  Scénario: E fait défiler les répliques puis termine la conversation
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du PNJ
    Et il appuie sur E
    Et il appuie sur E
    Et il appuie sur E
    Et il appuie sur E
    Alors aucune réplique ne s'affiche

  Scénario: Le PNJ accepte la quête de poursuite
    Étant donné un personnage au point de départ
    Quand il accepte la quête du PNJ
    Alors la quête du rebelle est acceptée

  Scénario: S'éloigner pendant le dialogue le ferme
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du PNJ
    Et il appuie sur E
    Et il s'éloigne du PNJ
    Alors aucune réplique ne s'affiche

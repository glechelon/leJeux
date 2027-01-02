# language: fr
Fonctionnalité: Contact avec le rebelle
  Le rebelle est un interlocuteur de la ruelle, comme le PNJ. À portée de
  lui, le joueur peut engager la conversation ; hors de portée, l'interaction
  disparaît.

  Scénario: S'approcher du rebelle permet de converser
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Alors le rebelle est à portée de conversation

  Scénario: S'éloigner du rebelle retire la possibilité de converser
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Et il s'éloigne du rebelle
    Alors le rebelle n'est plus à portée de conversation

  Scénario: Le rebelle renvoie vers le PNJ sans quête
    Étant donné un personnage au point de départ
    Quand il se téléporte à côté du rebelle
    Et il appuie sur E
    Alors la réplique « Parle d'abord au PNJ. » s'affiche

  Scénario: E ouvre la conversation avec le rebelle après la quête
    Étant donné un personnage au point de départ
    Quand il accepte la quête du PNJ
    Et il se téléporte à côté du rebelle
    Et il appuie sur E
    Alors la réplique « Tu veux du travail ? Reste à ma portée. » s'affiche

  Scénario: Le scan E est verrouillé au début
    Étant donné un personnage au point de départ
    Quand il accepte la quête du PNJ
    Et il se téléporte à côté du rebelle
    Et il appuie sur E 4 fois
    Et il se téléporte à la trace active
    Et il appuie sur E
    Alors aucun scan n'est démarré

  Scénario: Le scan E fonctionne après déblocage
    Étant donné un personnage au point de départ
    Quand il accepte la quête du PNJ
    Et il se téléporte à côté du rebelle
    Et il appuie sur E 4 fois
    Et il débloque le scan E pour le test
    Et il se téléporte à la trace active
    Et il appuie sur E
    Et il maintient E pendant 3.2 secondes
    Alors la position du rebelle est révélée

  Scénario: Deux analyses de traces intercalent les fuites puis la capture
    Étant donné un personnage au point de départ
    Quand il accepte la quête du PNJ
    Et il se téléporte à côté du rebelle
    Et il appuie sur E 4 fois
    Alors le rebelle s'est déplacé
    Quand il se téléporte à la trace active
    Et il analyse la trace active avec le chat
    Et il attend 3.2 secondes
    Alors la position du rebelle est révélée
    Quand il lance la poursuite avec le chat
    Alors la poursuite automatique est active
    Quand il laisse le pilote automatique arriver au rebelle
    Et il appuie sur E 3 fois
    Alors le rebelle s'est encore déplacé
    Quand il se téléporte à la trace active
    Et il analyse la trace active avec le chat
    Et il attend 3.2 secondes
    Alors la position du rebelle est révélée
    Quand il se téléporte à côté du rebelle
    Et il appuie sur E 3 fois
    Alors le joueur est capturé
    Et la quête du rebelle est terminée
    Et le joueur possède 100 Kryptocoins

#!/usr/bin/env python3
"""Génère les trois personnages chibi low-poly, en pièces rigides.

Usage: python3 outillage/generer_personnages.py
"""
from pathlib import Path

from glb_utils import Primitive, ajouter_box, construire_glb

RACINE = Path(__file__).resolve().parent.parent

PROFILS = {
    "punk": {
        "variante": "punk",
        "couleurs": {
            "peau": (0.78, 0.52, 0.36),
            "cheveux": (0.72, 0.05, 0.04),
            "veste": (0.08, 0.10, 0.16),
            "pantalon": (0.12, 0.13, 0.18),
            "bottes": (0.035, 0.035, 0.045),
            "sombre": (0.025, 0.025, 0.035),
            "accent": (0.85, 0.10, 0.08),
        },
    },
    "pnj_cyberpunk": {
        "variante": "cyberpunk",
        "couleurs": {
            "peau": (0.62, 0.40, 0.28),
            "cheveux": (0.28, 0.08, 0.38),
            "veste": (0.04, 0.32, 0.36),
            "pantalon": (0.16, 0.10, 0.24),
            "bottes": (0.04, 0.05, 0.08),
            "sombre": (0.02, 0.03, 0.05),
            "accent": (0.05, 0.75, 0.82),
        },
    },
    "rebelle": {
        "variante": "rebelle",
        "couleurs": {
            "peau": (0.42, 0.30, 0.24),
            "cheveux": (0.035, 0.04, 0.05),
            "veste": (0.09, 0.10, 0.12),
            "pantalon": (0.055, 0.06, 0.075),
            "bottes": (0.025, 0.025, 0.03),
            "sombre": (0.015, 0.018, 0.022),
            "accent": (0.24, 0.055, 0.065),
        },
    },
}


class Partie:
    def __init__(self, indices):
        self.indices = indices
        self.primitives = {}

    def boite(self, nom, centre, dimensions):
        if nom not in self.primitives:
            self.primitives[nom] = Primitive(self.indices[nom])
        ajouter_box(self.primitives[nom], centre, dimensions)

    def liste(self):
        return list(self.primitives.values())


def materiaux(couleurs):
    return [
        {
            "name": nom,
            "pbrMetallicRoughness": {
                "baseColorFactor": list(couleur) + [1.0],
                "metallicFactor": 0.0,
                "roughnessFactor": 0.85,
            },
        }
        for nom, couleur in couleurs.items()
    ]


def construire_jambe(indices, cote):
    signe = -1 if cote == "gauche" else 1
    partie = Partie(indices)
    partie.boite("pantalon", (0.0, -0.15, 0.0), (0.16, 0.30, 0.18))
    partie.boite("bottes", (0.0, -0.36, 0.04), (0.18, 0.12, 0.28))
    return {
        "nom": f"jambe_{cote}",
        "translation": [signe * 0.11, 0.42, 0.0],
        "primitives": partie.liste(),
    }


def construire_bras(indices, cote):
    signe = -1 if cote == "gauche" else 1
    partie = Partie(indices)
    partie.boite("veste", (0.0, -0.10, 0.0), (0.14, 0.24, 0.18))
    partie.boite("veste", (0.0, -0.25, 0.01), (0.13, 0.16, 0.16))
    partie.boite("peau", (0.0, -0.35, 0.02), (0.14, 0.12, 0.16))
    return {
        "nom": f"bras_{cote}",
        "translation": [signe * 0.28, 0.30, 0.0],
        "primitives": partie.liste(),
    }


def construire_tete(indices, variante):
    partie = Partie(indices)
    partie.boite("peau", (0.0, 0.0, 0.0), (0.14, 0.10, 0.14))
    partie.boite("peau", (0.0, 0.19, 0.0), (0.50, 0.34, 0.42))

    if variante == "cyberpunk":
        partie.boite("accent", (0.0, 0.22, 0.22), (0.42, 0.07, 0.035))
    elif variante == "rebelle":
        partie.boite("sombre", (0.0, 0.15, 0.22), (0.34, 0.12, 0.04))
    else:
        for x in (-0.10, 0.10):
            partie.boite("sombre", (x, 0.22, 0.215), (0.06, 0.05, 0.025))
        partie.boite("peau", (0.0, 0.15, 0.23), (0.06, 0.06, 0.05))
        partie.boite("sombre", (0.0, 0.09, 0.215), (0.10, 0.02, 0.02))

    partie.boite("cheveux", (0.0, 0.36, -0.01), (0.52, 0.06, 0.44))
    partie.boite("cheveux", (0.0, 0.19, -0.22), (0.52, 0.32, 0.06))
    for x in (-0.24, 0.24):
        partie.boite("cheveux", (x, 0.18, -0.02), (0.04, 0.28, 0.36))
    if variante == "punk":
        for z in (-0.12, 0.0, 0.12):
            partie.boite("cheveux", (0.0, 0.39, z), (0.10, 0.06, 0.12))
    else:
        partie.boite("cheveux", (0.0, 0.39, -0.01), (0.48, 0.06, 0.40))

    return {
        "nom": "tete",
        "translation": [0.0, 0.36, 0.0],
        "primitives": partie.liste(),
    }


def construire_torse(indices, variante):
    partie = Partie(indices)
    partie.boite("pantalon", (0.0, 0.03, 0.0), (0.36, 0.12, 0.22))
    partie.boite("veste", (0.0, 0.20, 0.0), (0.42, 0.32, 0.26))

    if variante == "punk":
        partie.boite("accent", (0.0, 0.20, 0.14), (0.06, 0.26, 0.025))
    elif variante == "cyberpunk":
        partie.boite("pantalon", (0.0, 0.20, -0.18), (0.36, 0.28, 0.14))
        for x in (-0.10, 0.10):
            partie.boite("accent", (x, 0.20, -0.26), (0.05, 0.20, 0.025))
        partie.boite("accent", (0.0, 0.20, 0.14), (0.24, 0.10, 0.025))
    else:
        partie.boite("accent", (0.0, 0.34, 0.0), (0.30, 0.08, 0.24))
        partie.boite("accent", (0.10, 0.20, 0.14), (0.08, 0.26, 0.025))

    return {
        "nom": "torse",
        "translation": [0.0, 0.42, 0.0],
        "primitives": partie.liste(),
        "enfants": [
            construire_tete(indices, variante),
            construire_bras(indices, "gauche"),
            construire_bras(indices, "droit"),
        ],
    }


def construire_personnage(profil):
    couleurs = PROFILS[profil]["couleurs"]
    indices = {nom: indice for indice, nom in enumerate(couleurs)}
    variante = PROFILS[profil]["variante"]
    return {
        "nom": "personnage",
        "primitives": [],
        "enfants": [
            construire_torse(indices, variante),
            construire_jambe(indices, "gauche"),
            construire_jambe(indices, "droit"),
        ],
    }


def construire_modele(profil):
    couleurs = PROFILS[profil]["couleurs"]
    return construire_glb(
        [],
        materiaux(couleurs),
        racine=construire_personnage(profil),
    )


def generer_tous():
    for profil in PROFILS:
        destination = RACINE / "assets" / "modeles" / f"{profil}.glb"
        destination.write_bytes(construire_modele(profil))
        print(f"généré : {destination}")


if __name__ == "__main__":
    generer_tous()

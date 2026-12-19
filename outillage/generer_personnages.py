#!/usr/bin/env python3
"""Génère les trois personnages low-poly sans skinning.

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


def construire_corps(boite):
    for x in (-0.16, 0.16):
        boite("bottes", (x, 0.09, 0.06), (0.22, 0.18, 0.38))
        boite("pantalon", (x, 0.52, 0.0), (0.20, 0.72, 0.22))
    boite("pantalon", (0.0, 0.90, 0.0), (0.48, 0.20, 0.28))
    boite("veste", (0.0, 1.20, 0.0), (0.64, 0.48, 0.34))
    boite("peau", (0.0, 1.45, 0.0), (0.16, 0.12, 0.16))
    boite("peau", (0.0, 1.59, 0.01), (0.40, 0.32, 0.36))
    for cote in (-1, 1):
        boite("veste", (cote * 0.39, 1.23, 0.0), (0.18, 0.42, 0.22))
        boite("veste", (cote * 0.46, 0.93, 0.02), (0.16, 0.30, 0.20))
        boite("peau", (cote * 0.48, 0.73, 0.03), (0.17, 0.16, 0.18))


def construire_visage(boite, variante):
    if variante != "cyberpunk":
        for x in (-0.09, 0.09):
            boite("sombre", (x, 1.63, 0.195), (0.055, 0.045, 0.025))
    if variante == "rebelle":
        boite("sombre", (0.0, 1.51, 0.20), (0.32, 0.14, 0.04))
        return
    boite("peau", (0.0, 1.55, 0.215), (0.07, 0.07, 0.06))
    boite("sombre", (0.0, 1.49, 0.195), (0.12, 0.025, 0.02))
    if variante == "cyberpunk":
        boite("accent", (0.0, 1.63, 0.20), (0.34, 0.08, 0.04))


def construire_accessoires(boite, variante):
    if variante == "punk":
        boite("cheveux", (0.0, 1.735, -0.01), (0.42, 0.05, 0.38))
        boite("cheveux", (0.0, 1.62, -0.17), (0.42, 0.28, 0.06))
        for z in (-0.12, 0.0, 0.12):
            boite("cheveux", (0.0, 1.75, z), (0.10, 0.10, 0.12))
        boite("accent", (0.0, 1.20, 0.18), (0.08, 0.42, 0.03))
        boite("accent", (-0.39, 1.39, 0.0), (0.20, 0.08, 0.24))
    elif variante == "cyberpunk":
        boite("cheveux", (0.0, 1.77, -0.01), (0.42, 0.06, 0.38))
        boite("cheveux", (0.0, 1.62, -0.17), (0.42, 0.28, 0.06))
        for x in (-0.20, 0.20):
            boite("cheveux", (x, 1.62, -0.02), (0.04, 0.26, 0.34))
        boite("pantalon", (0.0, 1.20, -0.25), (0.44, 0.38, 0.18))
        for x in (-0.12, 0.12):
            boite("accent", (x, 1.20, -0.35), (0.06, 0.26, 0.03))
        boite("accent", (0.39, 1.39, 0.0), (0.20, 0.08, 0.24))
        boite("accent", (0.0, 1.25, 0.18), (0.26, 0.12, 0.03))
    else:
        boite("cheveux", (0.0, 1.77, -0.01), (0.46, 0.06, 0.42))
        boite("cheveux", (0.0, 1.60, -0.19), (0.46, 0.38, 0.08))
        for x in (-0.21, 0.21):
            boite("cheveux", (x, 1.60, 0.0), (0.06, 0.36, 0.40))
        boite("accent", (0.0, 1.43, 0.02), (0.30, 0.10, 0.24))
        boite("accent", (0.12, 1.20, 0.18), (0.10, 0.44, 0.03))


def construire_primitives(profil):
    couleurs = PROFILS[profil]["couleurs"]
    primitives = [Primitive(indice) for indice in range(len(couleurs))]
    indices = {nom: indice for indice, nom in enumerate(couleurs)}

    def boite(nom, centre, dimensions):
        ajouter_box(primitives[indices[nom]], centre, dimensions)

    variante = PROFILS[profil]["variante"]
    construire_corps(boite)
    construire_visage(boite, variante)
    construire_accessoires(boite, variante)
    return primitives


def construire_modele(profil):
    couleurs = PROFILS[profil]["couleurs"]
    return construire_glb(construire_primitives(profil), materiaux(couleurs))


def generer_tous():
    for profil in PROFILS:
        destination = RACINE / "assets" / "modeles" / f"{profil}.glb"
        destination.write_bytes(construire_modele(profil))
        print(f"généré : {destination}")


if __name__ == "__main__":
    generer_tous()

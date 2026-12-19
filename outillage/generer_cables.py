#!/usr/bin/env python3
"""Génère assets/modeles/cables.glb au-dessus de la ruelle.

Usage: python3 outillage/generer_cables.py
"""
import math
from pathlib import Path

from glb_utils import Primitive, ajouter_tube, construire_glb

RACINE = Path(__file__).resolve().parent.parent


def materiaux():
    return [
        {"name": "cable_sombre", "pbrMetallicRoughness": {"baseColorFactor": [0.03, 0.035, 0.05, 1], "roughnessFactor": 0.8}},
        {"name": "cable_cyan", "pbrMetallicRoughness": {"baseColorFactor": [0.1, 0.9, 1.0, 1], "roughnessFactor": 0.3}, "emissiveFactor": [0.1, 0.9, 1.0]},
        {"name": "cable_magenta", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.1, 0.6, 1], "roughnessFactor": 0.3}, "emissiveFactor": [1.0, 0.1, 0.6]},
    ]


def construire_primitives():
    sombre = Primitive(0)
    cyan = Primitive(1)
    magenta = Primitive(2)
    specs = [
        (sombre, 4.8, -6.0, 0.35),
        (cyan, 5.4, -1.0, 0.55),
        (magenta, 4.6, 4.0, 0.45),
        (sombre, 6.0, 7.0, 0.65),
    ]
    for primitive, hauteur, z, fleche in specs:
        points = []
        for i in range(17):
            t = i / 16
            points.append((
                -5.0 + 10.0 * t,
                hauteur - fleche * 4.0 * t * (1.0 - t),
                z + 0.25 * math.sin(math.pi * t),
            ))
        for debut, fin in zip(points, points[1:]):
            ajouter_tube(primitive, debut, fin, 0.025, 6)
    return [sombre, cyan, magenta]


def main() -> None:
    destination = RACINE / "assets" / "modeles" / "cables.glb"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(construire_glb(construire_primitives(), materiaux()))
    print(f"généré : {destination}")


if __name__ == "__main__":
    main()

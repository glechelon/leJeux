#!/usr/bin/env python3
"""Génère assets/modeles/poubelle.glb avec quelques déchets.

Usage: python3 outillage/generer_poubelle.py
"""
from pathlib import Path

from glb_utils import Primitive, ajouter_box, construire_glb

RACINE = Path(__file__).resolve().parent.parent


def materiaux():
    return [
        {"name": "poubelle", "pbrMetallicRoughness": {"baseColorFactor": [0.08, 0.32, 0.28, 1], "roughnessFactor": 0.85}},
        {"name": "couvercle", "pbrMetallicRoughness": {"baseColorFactor": [0.35, 0.38, 0.42, 1], "roughnessFactor": 0.8}},
        {"name": "dechets_orange", "pbrMetallicRoughness": {"baseColorFactor": [0.9, 0.35, 0.08, 1], "roughnessFactor": 0.85}},
        {"name": "dechets_bleu", "pbrMetallicRoughness": {"baseColorFactor": [0.08, 0.5, 0.75, 1], "roughnessFactor": 0.85}},
    ]


def construire_primitives():
    corps = Primitive(0)
    ajouter_box(corps, (0, 0, 0), (0.55, 0.7, 0.45))

    couvercle = Primitive(1)
    ajouter_box(couvercle, (0, 0.39, 0), (0.62, 0.08, 0.5))
    ajouter_box(couvercle, (0, 0.46, 0), (0.2, 0.06, 0.08))

    orange = Primitive(2)
    ajouter_box(orange, (-0.42, -0.28, 0.25), (0.14, 0.12, 0.12))
    ajouter_box(orange, (0.38, -0.28, -0.28), (0.12, 0.1, 0.16))

    bleu = Primitive(3)
    ajouter_box(bleu, (0.1, -0.29, 0.38), (0.12, 0.1, 0.12))
    ajouter_box(bleu, (-0.15, -0.28, -0.38), (0.16, 0.1, 0.1))

    return [corps, couvercle, orange, bleu]


def main() -> None:
    destination = RACINE / "assets" / "modeles" / "poubelle.glb"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(construire_glb(construire_primitives(), materiaux()))
    print(f"généré : {destination}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Génère la voiture low-poly et sa texture carbone plate en Python pur.

Usage: python3 outillage/generer_voiture.py
"""
from pathlib import Path

from glb_utils import (
    Primitive,
    ajouter_box,
    ajouter_cabine,
    ajouter_cylindre_x,
    construire_glb,
    encoder_png,
    image_data_uri,
)

RACINE = Path(__file__).resolve().parent.parent


def carbone(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    panneau_x = x // max(1, largeur // 4)
    panneau_y = y // max(1, hauteur // 4)
    base = 30 + 8 * ((panneau_x + panneau_y) % 2)
    if x % max(1, largeur // 4) < 3 or y % max(1, hauteur // 4) < 3:
        base -= 8
    return (base, base + 2, base + 6, 255)


def materiaux():
    return [
        {"name": "carbone", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1], "baseColorTexture": {"index": 0}, "metallicFactor": 0.5, "roughnessFactor": 0.35}},
        {"name": "vitres", "pbrMetallicRoughness": {"baseColorFactor": [0.04, 0.12, 0.2, 1], "metallicFactor": 0.2, "roughnessFactor": 0.2}},
        {"name": "roues", "pbrMetallicRoughness": {"baseColorFactor": [0.025, 0.025, 0.035, 1], "roughnessFactor": 0.8}},
        {"name": "neon_cyan", "pbrMetallicRoughness": {"baseColorFactor": [0.1, 0.9, 1.0, 1], "roughnessFactor": 0.3}, "emissiveFactor": [0.1, 0.9, 1.0]},
        {"name": "neon_rouge", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.08, 0.25, 1], "roughnessFactor": 0.3}, "emissiveFactor": [1.0, 0.08, 0.25]},
    ]


def construire_primitives():
    carrosserie = Primitive(0)
    ajouter_box(carrosserie, (0, -0.15, 0), (1.8, 0.45, 4.0))
    ajouter_box(carrosserie, (0, 0.12, 1.25), (1.65, 0.25, 1.2))

    cabine = Primitive(1)
    ajouter_cabine(cabine)

    roues = Primitive(2)
    for x in (-0.95, 0.95):
        for z in (-1.25, 1.25):
            ajouter_cylindre_x(roues, (x, -0.45, z), 0.35, 0.18, segments=12)

    neon_cyan = Primitive(3)
    for x in (-0.55, 0.55):
        ajouter_box(neon_cyan, (x, 0.0, 2.03), (0.35, 0.12, 0.08))
    for x in (-0.91, 0.91):
        ajouter_box(neon_cyan, (x, -0.05, 0), (0.04, 0.08, 2.4))

    neon_rouge = Primitive(4)
    for x in (-0.55, 0.55):
        ajouter_box(neon_rouge, (x, -0.05, -2.03), (0.35, 0.12, 0.08))

    return [carrosserie, cabine, roues, neon_cyan, neon_rouge]


def main() -> None:
    destination = RACINE / "assets" / "modeles" / "voiture_futuriste.glb"
    destination.parent.mkdir(parents=True, exist_ok=True)
    image = encoder_png(512, 512, carbone)
    images = [{"uri": image_data_uri(image), "mimeType": "image/png"}]
    textures = [{"source": 0, "sampler": 0}]
    destination.write_bytes(
        construire_glb(construire_primitives(), materiaux(), images, textures)
    )
    print(f"généré : {destination}")


if __name__ == "__main__":
    main()

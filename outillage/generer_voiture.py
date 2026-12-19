#!/usr/bin/env python3
"""Génère assets/modeles/voiture_futuriste.glb en Python pur.

Usage: python3 outillage/generer_voiture.py
"""
import math
from pathlib import Path

from glb_utils import (
    Primitive,
    ajouter_box,
    ajouter_cabine,
    ajouter_cylindre_x,
    construire_glb,
    encoder_png,
    hashr,
    image_data_uri,
)

RACINE = Path(__file__).resolve().parent.parent


def carbone(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    u, v = x / largeur * 64, y / hauteur * 64
    cellule_x, cellule_y = int(u), int(v)
    local_u, local_v = u - cellule_x, v - cellule_y
    warp = (cellule_x + cellule_y) % 4 < 2
    profil = 4 * (local_v if warp else local_u) * (1 - (local_v if warp else local_u))
    strand = 0.5 + 0.5 * math.sin(
        (local_u * 12 + local_v * 3) * math.pi if warp else (local_v * 12 + local_u * 3) * math.pi
    )
    base = 25 + 45 * profil + 15 * strand + hashr(x // 2, y // 2, 77) * 10
    if local_u < 0.06 or local_v < 0.06:
        base -= 12
    if (cellule_x - cellule_y) % 4 == 0:
        base += 8
    base = max(0, min(255, int(base)))
    return (base, min(255, base + 3), min(255, base + 7), 255)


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
            ajouter_cylindre_x(roues, (x, -0.45, z), 0.35, 0.18)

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
    image = encoder_png(1024, 1024, carbone)
    images = [{"uri": image_data_uri(image), "mimeType": "image/png"}]
    textures = [{"source": 0, "sampler": 0}]
    destination.write_bytes(
        construire_glb(construire_primitives(), materiaux(), images, textures)
    )
    print(f"généré : {destination}")


if __name__ == "__main__":
    main()

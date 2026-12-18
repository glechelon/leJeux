#!/usr/bin/env python3
"""Boîte englobante mondiale d'un modèle glTF (.glb ou .gltf).

Les min/max des accessors POSITION sont exprimés dans le repère LOCAL de
chaque primitive : il faut les transformer par la hiérarchie de nœuds
(TRS ou matrix) pour connaître l'encombrement réel à l'écran. C'est cette
boîte mondiale qui sert au placement dans une scène (sol, collisions).

Usage: python3 outillage/bounds_modele.py <modele.glb|modele.gltf>
Sortie : bounds monde, dimensions, position.y pour poser le modèle au sol,
centre x/z. Aucune dépendance externe (stdlib only).
"""
import json
import struct
import sys
from pathlib import Path


def lire_json(modele: Path) -> dict:
    if modele.suffix == ".glb":
        data = modele.read_bytes()
        if data[:4] != b"glTF":
            raise ValueError("magic GLB invalide")
        longueur_json = struct.unpack("<I", data[12:16])[0]
        return json.loads(data[20 : 20 + longueur_json])
    return json.loads(modele.read_text())


def identite() -> list:
    return [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]


def multiplier(a: list, b: list) -> list:
    return [
        [sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)]
        for i in range(4)
    ]


def matrice_noeud(noeud: dict) -> list:
    if "matrix" in noeud:
        m = noeud["matrix"]  # column-major glTF
        return [
            [m[0], m[4], m[8], m[12]],
            [m[1], m[5], m[9], m[13]],
            [m[2], m[6], m[10], m[14]],
            [m[3], m[7], m[11], m[15]],
        ]
    translation = noeud.get("translation", [0, 0, 0])
    x, y, z, w = noeud.get("rotation", [0, 0, 0, 1])
    echelle = noeud.get("scale", [1, 1, 1])
    rotation = [
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ]
    m = identite()
    for i in range(3):
        for j in range(3):
            m[i][j] = rotation[i][j] * echelle[j]
        m[i][3] = translation[i]
    return m


def transformer(m: list, p: list) -> list:
    return [sum(m[i][j] * p[j] for j in range(3)) + m[i][3] for i in range(3)]


def bounds_mondaux(gltf: dict) -> tuple:
    minimum = [float("inf")] * 3
    maximum = [float("-inf")] * 3

    def explorer(index: int, parent: list) -> None:
        noeud = gltf["nodes"][index]
        monde = multiplier(parent, matrice_noeud(noeud))
        if "mesh" in noeud:
            for primitive in gltf["meshes"][noeud["mesh"]]["primitives"]:
                acc = gltf["accessors"][primitive["attributes"]["POSITION"]]
                bas, haut = acc["min"], acc["max"]
                for cx in (bas[0], haut[0]):
                    for cy in (bas[1], haut[1]):
                        for cz in (bas[2], haut[2]):
                            p = transformer(monde, [cx, cy, cz])
                            for i in range(3):
                                minimum[i] = min(minimum[i], p[i])
                                maximum[i] = max(maximum[i], p[i])
        for enfant in noeud.get("children", []):
            explorer(enfant, monde)

    for racine in gltf["scenes"][gltf.get("scene", 0)]["nodes"]:
        explorer(racine, identite())
    return minimum, maximum


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    modele = Path(sys.argv[1])
    minimum, maximum = bounds_mondaux(lire_json(modele))
    dimensions = [round(haut - bas, 3) for bas, haut in zip(minimum, maximum)]
    print(f"bounds mondiaux min : {[round(v, 3) for v in minimum]}")
    print(f"bounds mondiaux max : {[round(v, 3) for v in maximum]}")
    print(f"dimensions (x, y, z) : {dimensions}")
    print(f"position.y pour poser au sol : {round(-minimum[1], 3)}")
    print(
        f"centre x/z : {round((minimum[0] + maximum[0]) / 2, 3)}, "
        f"{round((minimum[2] + maximum[2]) / 2, 3)}"
    )


if __name__ == "__main__":
    main()

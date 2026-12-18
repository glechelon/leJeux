#!/usr/bin/env python3
"""Génère assets/mire_texture.gltf : quad 2x2 au sol, texture 8x8 à 4 quadrants
roge/vert/bleu/blanc. Asset de test du pipeline texturé (jalon M3d).
Usage: python3 outillage/generer_mire_texture.py
"""
import base64
import json
import struct
import zlib
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent

COULEURS = {
    "rouge": (255, 0, 0, 255),
    "vert": (0, 255, 0, 255),
    "bleu": (0, 0, 255, 255),
    "blanc": (255, 255, 255, 255),
}


def png_8x8() -> bytes:
    lignes = []
    for y in range(8):
        ligne = bytearray([0])  # filtre None
        for x in range(8):
            quadrant = ("rouge" if x < 4 else "vert") if y < 4 else ("bleu" if x < 4 else "blanc")
            ligne += bytes(COULEURS[quadrant])
        lignes.append(bytes(ligne))
    brut = b"".join(lignes)

    def chunk(type_, donnees):
        return (
            struct.pack(">I", len(donnees))
            + type_
            + donnees
            + struct.pack(">I", zlib.crc32(type_ + donnees) & 0xFFFFFFFF)
        )

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", 8, 8, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(brut))
        + chunk(b"IEND", b"")
    )


def buffer_geometrie() -> bytes:
    positions = [(-1, 0, -1), (1, 0, -1), (1, 0, 1), (-1, 0, 1)]
    normales = [(0, 1, 0)] * 4
    uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
    indices = [0, 1, 2, 0, 2, 3]
    brut = b""
    for valeurs in (positions, normales):
        for v in valeurs:
            brut += struct.pack("<3f", *v)
    for v in uvs:
        brut += struct.pack("<2f", *v)
    for i in indices:
        brut += struct.pack("<H", i)
    return brut


def main() -> None:
    brut = buffer_geometrie()
    gltf = {
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [
            {
                "primitives": [
                    {
                        "attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2},
                        "indices": 3,
                        "material": 0,
                    }
                ]
            }
        ],
        "materials": [
            {
                "pbrMetallicRoughness": {
                    "baseColorTexture": {"index": 0},
                    "baseColorFactor": [1, 1, 1, 1],
                }
            }
        ],
        "textures": [{"source": 0}],
        "images": [
            {
                "uri": "data:image/png;base64,"
                + base64.b64encode(png_8x8()).decode(),
                "mimeType": "image/png",
            }
        ],
        "buffers": [
            {
                "byteLength": len(brut),
                "uri": "data:application/octet-stream;base64,"
                + base64.b64encode(brut).decode(),
            }
        ],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": 48, "target": 34962},
            {"buffer": 0, "byteOffset": 48, "byteLength": 48, "target": 34962},
            {"buffer": 0, "byteOffset": 96, "byteLength": 32, "target": 34962},
            {"buffer": 0, "byteOffset": 128, "byteLength": 12, "target": 34963},
        ],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": 4,
                "type": "VEC3",
                "min": [-1, 0, -1],
                "max": [1, 0, 1],
            },
            {"bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2"},
            {"bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR"},
        ],
    }
    destination = RACINE / "assets" / "mire_texture.gltf"
    destination.write_text(json.dumps(gltf, indent=2))
    print(f"généré : {destination}")


if __name__ == "__main__":
    main()

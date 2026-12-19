#!/usr/bin/env python3
"""Génère les textures low-poly/cartoon de la ruelle, sans dépendance.

Usage: python3 outillage/generer_ruelle.py
"""
import struct
import zlib
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent


def hashr(x: int, y: int, salt: int = 0) -> float:
    valeur = (x * 374761393 + y * 668265263 + salt * 1442695041) & 0xFFFFFFFF
    valeur = ((valeur ^ (valeur >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((valeur ^ (valeur >> 16)) & 0xFFFF) / 65535.0


def facade(
    x: int,
    y: int,
    largeur: int,
    hauteur: int,
    fond: tuple,
    vitre: tuple,
    structure: tuple,
    colonnes: int,
    rangees: int,
) -> tuple:
    u, v = x / largeur, y / hauteur
    local_u, local_v = (u * colonnes) % 1, (v * rangees) % 1
    if local_u < 0.06 or local_v < 0.06:
        return structure
    if 0.16 < local_u < 0.84 and 0.18 < local_v < 0.82:
        if (int(u * colonnes) + int(v * rangees)) % 4 == 0:
            return vitre
        return tuple(max(0, composant - 18) for composant in vitre[:3]) + (255,)
    if 0.88 < local_u < 0.94:
        return structure
    return fond


def facade_a(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    return facade(x, y, largeur, hauteur, (52, 62, 82, 255), (80, 150, 170, 255), (25, 30, 45, 255), 6, 8)


def facade_b(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    return facade(x, y, largeur, hauteur, (82, 62, 82, 255), (170, 110, 160, 255), (38, 28, 45, 255), 5, 6)


def facade_c(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    return facade(x, y, largeur, hauteur, (42, 72, 78, 255), (80, 180, 170, 255), (20, 35, 42, 255), 4, 9)


def facade_d(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    return facade(x, y, largeur, hauteur, (70, 58, 88, 255), (140, 120, 190, 255), (30, 25, 45, 255), 5, 7)


def asphalte(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    if x % 128 < 3 or y % 128 < 3:
        return (28, 32, 45, 255)
    return (48, 54, 70, 255)


def trottoir(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    cellule_x, cellule_y = max(1, largeur // 8), max(1, hauteur // 8)
    if x % cellule_x < 3 or y % cellule_y < 3:
        return (80, 85, 100, 255)
    return (150, 155, 165, 255)


def ville(salt: int):
    hauteurs = [0.35 + hashr(bloc, 0, salt + 30) * 0.55 for bloc in range(32)]

    def pixel(x: int, y: int, largeur: int, hauteur: int) -> tuple:
        u, v = x / largeur, y / hauteur
        ciel = (8, 12, 28, 255) if v < 0.55 else (15, 20, 40, 255)
        dx, dy = (x - 0.8 * largeur) / hauteur, (y - 0.2 * hauteur) / hauteur
        if dx * dx + dy * dy < 0.025 ** 2:
            return (190, 200, 210, 255)
        if v < 0.5 and hashr(x // 8, y // 8, salt + 20) > 0.998:
            return (220, 220, 190, 255)

        bloc = min(31, int(u * 32))
        haut = 1.0 - hauteurs[bloc]
        if v >= haut:
            local_u = (u * 32) % 1
            neon = (80, 190, 220, 255) if salt != 2 else (220, 90, 180, 255)
            if local_u < 0.035 or local_u > 0.965:
                return neon
            local_v = (v * 48) % 1
            if 0.22 < (u * 96) % 1 < 0.55 and 0.25 < local_v < 0.55:
                if (int(u * 96) + int(v * 48)) % 3 != 0:
                    return neon
            return (12 + salt % 5, 18, 32, 255)
        return ciel

    return pixel


def png(largeur: int, hauteur: int, pixel) -> bytes:
    lignes = []
    for y in range(hauteur):
        ligne = bytearray([0])
        for x in range(largeur):
            ligne += bytes(pixel(x, y, largeur, hauteur))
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
        + chunk(b"IHDR", struct.pack(">IIBBBBB", largeur, hauteur, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(brut))
        + chunk(b"IEND", b"")
    )


def main() -> None:
    dossier = RACINE / "assets" / "textures"
    dossier.mkdir(parents=True, exist_ok=True)
    textures = {
        "facade_a.png": (512, 512, facade_a),
        "facade_b.png": (512, 512, facade_b),
        "facade_c.png": (512, 512, facade_c),
        "facade_d.png": (512, 512, facade_d),
        "asphalte.png": (1024, 1024, asphalte),
        "trottoir.png": (256, 256, trottoir),
        "ville_nord.png": (2048, 1024, ville(1)),
        "ville_sud.png": (2048, 1024, ville(2)),
        "ville_cote.png": (2048, 1024, ville(3)),
    }
    for nom, (largeur, hauteur, pixel) in textures.items():
        destination = dossier / nom
        destination.write_bytes(png(largeur, hauteur, pixel))
        print(f"généré : {destination}")


if __name__ == "__main__":
    main()

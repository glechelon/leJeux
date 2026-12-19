#!/usr/bin/env python3
"""Génère les textures HD de la ruelle M3h, sans dépendance externe.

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


def gris(valeur: float) -> tuple:
    valeur = max(0, min(255, int(valeur)))
    return (valeur, valeur, valeur, 255)


def facade_a(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    u, v = x / largeur, y / hauteur
    base = 55 + hashr(x, y, 1) * 25
    local_u, local_v = (u * 8) % 1, (v * 8) % 1
    if local_u < 0.04 or local_v < 0.04:
        base -= 25
    if 0.12 < local_u < 0.88 and 0.12 < local_v < 0.88:
        return gris(90 + hashr(x, y, 9) * 100)
    if 0.92 < local_u < 0.98 or 0.12 < local_v < 0.18:
        return gris(220)
    return gris(base)


def facade_b(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    u, v = x / largeur, y / hauteur
    base = 70 + hashr(x, y, 2) * 25
    local_u, local_v = (u * 6) % 1, (v * 5) % 1
    if local_u < 0.05 or local_v < 0.05:
        base -= 30
    if 0.1 < local_u < 0.9 and 0.15 < local_v < 0.85:
        return gris(110 + hashr(x, y, 10) * 100)
    if 0.9 < local_u < 0.96:
        return gris(225)
    return gris(base)


def facade_c(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    u, v = x / largeur, y / hauteur
    base = 45 + hashr(x, y, 11) * 25
    local_u, local_v = (u * 4) % 1, (v * 10) % 1
    if local_u < 0.06 or local_v < 0.04:
        base -= 20
    if 0.12 < local_u < 0.88 and 0.15 < local_v < 0.85:
        return gris(80 + hashr(x, y, 12) * 130)
    if 0.88 < local_u < 0.96:
        return gris(230)
    return gris(base)


def facade_d(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    u, v = x / largeur, y / hauteur
    base = 80 + hashr(x, y, 13) * 25
    local_u, local_v = (u * 5) % 1, (v * 6) % 1
    if local_u < 0.04 or local_v < 0.06:
        base -= 35
    if 0.15 < local_u < 0.85 and 0.2 < local_v < 0.8:
        return gris(120 + hashr(x, y, 14) * 90)
    if 0.2 < local_v < 0.26:
        return gris(215)
    return gris(base)


def asphalte(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    valeur = 65 + hashr(x, y, 4) * 50
    if hashr(x // 3, y // 3, 8) > 0.94:
        valeur += 25
    if (x * 7 + y * 11) % 53 == 0:
        valeur -= 25
    return gris(valeur)


def trottoir(x: int, y: int, largeur: int, hauteur: int) -> tuple:
    cellule_x, cellule_y = max(1, largeur // 8), max(1, hauteur // 16)
    if x % cellule_x < 2 or y % cellule_y < 2:
        return gris(75)
    valeur = 145 + hashr(x, y, 5) * 25
    if y % cellule_y == 2:
        valeur += 25
    return gris(valeur)


def ville(salt: int):
    hauteurs = [0.35 + hashr(bloc, 0, salt + 30) * 0.55 for bloc in range(32)]

    def pixel(x: int, y: int, largeur: int, hauteur: int) -> tuple:
        u, v = x / largeur, y / hauteur
        ciel = (
            int(8 + 16 * v),
            int(10 + 18 * v),
            int(22 + 30 * v),
            255,
        )
        dx, dy = (x - 0.8 * largeur) / hauteur, (y - 0.2 * hauteur) / hauteur
        if dx * dx + dy * dy < 0.025 ** 2:
            return (190, 200, 210, 255)
        if v < 0.6 and hashr(x // 4, y // 4, salt + 20) > 0.997:
            return (220, 220, 190, 255)

        bloc = min(31, int(u * 32))
        haut = 1.0 - hauteurs[bloc]
        if v >= haut:
            local_u = (u * 32) % 1
            neon = (80, 190, 220, 255) if salt != 2 else (220, 90, 180, 255)
            if local_u < 0.025 or local_u > 0.975:
                return neon
            local_v = (v * 64) % 1
            if 0.2 < (u * 128) % 1 < 0.5 and 0.25 < local_v < 0.55:
                if hashr(x // 4, y // 4, salt + 40) > 0.45:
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

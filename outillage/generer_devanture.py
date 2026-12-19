#!/usr/bin/env python3
"""Génère les textures de devantures de magasins émissives (M3g) :
trois variantes thématiques en niveaux de gris 128x128, teintes ensuite
par la couleur de chaque devanture dans le RON.

  assets/textures/devanture_bar.png      -> enseigne avec chope de bière
  assets/textures/devanture_magasin.png  -> enseigne avec panier
  assets/textures/devanture_police.png   -> enseigne avec badge de sheriff

Composition (haut -> bas) : cadre sombre, bandeau d'enseigne avec icône
et texte lumineux (mini-font 5x7 versionné ci-dessous), vitrine
quadrillée, porte. Émissive : les zones claires
ressortent en pleine couleur, les zones sombres restent sombres.
Python pur (struct+zlib), sans PIL, comme generer_mire_texture.py.

Usage: python3 outillage/generer_devanture.py
"""
import math
import struct
import zlib
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
LARGEUR = 128
HAUTEUR = 128
ICON_TAILLE = 24
ICON_X = (LARGEUR - ICON_TAILLE) // 2
ICON_Y = 10
TEXT_Y = 38

# Mini-font pixel 5x7 versionné dans le script (pas de police externe).
POLICE_5X7 = {
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "B": ["11110", "10001", "10001", "11110", "10001", "10001", "11110"],
    "C": ["01110", "10001", "10000", "10000", "10000", "10001", "01110"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "G": ["01110", "10001", "10000", "10111", "10001", "10001", "01110"],
    "I": ["11111", "00100", "00100", "00100", "00100", "00100", "11111"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "M": ["10001", "11011", "10101", "10001", "10001", "10001", "10001"],
    "N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
}

TEXTES = {"bar": "BAR", "magasin": "MAGASIN", "police": "POLICE"}


def pixels_texte(texte: str) -> set:
    """Pixels lumineux du texte centré horizontalement sous l'icône."""
    largeur_texte = len(texte) * 6 - 1
    depart = (LARGEUR - largeur_texte) // 2
    pixels = set()
    for indice, lettre in enumerate(texte):
        for ligne, bits in enumerate(POLICE_5X7[lettre]):
            for col, bit in enumerate(bits):
                if bit == "1":
                    pixels.add((depart + indice * 6 + col, TEXT_Y + ligne))
    return pixels


# --- Icônes (24x24, True = lumineux, False = détail sombre, None = hors icône)


def icone_barre_biere(ix: int, iy: int):
    """Chope de bière : mousse en haut, corps, anse en anneau."""
    if 1 <= ix < 15 and iy == 0 and (3 <= ix < 6 or 9 <= ix < 12):
        return True  # bosses de mousse
    if 1 <= ix < 15 and 1 <= iy < 5:
        return True  # mousse
    if 1 <= ix < 15 and iy == 5:
        return False  # séparation mousse/bière
    if 1 <= ix < 15 and 6 <= iy < 24:
        return True  # corps de la chope
    # Anse : anneau à droite du corps
    if 15 <= ix < 21 and 9 <= iy < 19:
        if 17 <= ix < 19 and 11 <= iy < 17:
            return None  # trou de l'anse
        return True
    return None


def icone_panier(ix: int, iy: int):
    """Panier : anse en U inversé, corbeille trapézoïdale quadrillée."""
    # Anse
    if (5 <= ix < 7 or 17 <= ix < 19) and 2 <= iy < 10:
        return True
    if 5 <= ix < 19 and 2 <= iy < 4:
        return True
    # Corbeille : demi-largeur 10 en haut -> 6 en bas
    if 10 <= iy < 24:
        t = (iy - 10) / 13
        demi = 10 - 4 * t
        if abs(ix + 0.5 - 12) <= demi:
            if ix % 4 == 0 or 16 <= iy < 17:
                return False  # tressage
            return True
    return None


def _etoile_polygone():
    """Les 10 sommets de l'étoile à 5 branches (centre 12,12)."""
    sommets = []
    for k in range(10):
        angle = math.radians(-90 + k * 36)
        rayon = 11 if k % 2 == 0 else 5
        sommets.append((12 + rayon * math.cos(angle), 12 + rayon * math.sin(angle)))
    return sommets


ETOILE = _etoile_polygone()


def _dans_polygone(x: float, y: float) -> bool:
    """Test rayon casting du point (x,y) dans le polygone ETOILE."""
    inside = False
    j = len(ETOILE) - 1
    for i in range(len(ETOILE)):
        xi, yi = ETOILE[i]
        xj, yj = ETOILE[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            inside = not inside
        j = i
    return inside


def icone_badge_sheriff(ix: int, iy: int):
    """Badge de sheriff : étoile à 5 branches avec médaillon central."""
    if not _dans_polygone(ix + 0.5, iy + 0.5):
        return None
    if math.hypot(ix + 0.5 - 12, iy + 0.5 - 12) < 3:
        return False  # médaillon central
    return True


ICONES = {
    "bar": icone_barre_biere,
    "magasin": icone_panier,
    "police": icone_badge_sheriff,
}


# --- Composition de la devanture


def valeur_pixel(x: int, y: int, icone, texte_pixels: set) -> int:
    # Cadre et montants latéraux
    if x < 8 or x >= LARGEUR - 8 or y < 8 or y >= HAUTEUR - 8:
        return 35
    # Bandeau d'enseigne : fond sombre, icône et texte lumineux
    if y < 52:
        if (x, y) in texte_pixels:
            return 255
        ix, iy = x - ICON_X, y - ICON_Y
        if 0 <= ix < ICON_TAILLE and 0 <= iy < ICON_TAILLE:
            pixel = icone(ix, iy)
            if pixel is not None:
                return 255 if pixel else 25
        return 25
    if y < 56:
        return 35
    # Vitrine quadrillée
    if y < 92:
        if x < 12 or x >= LARGEUR - 12:
            return 35
        if 40 <= x < 44 or 76 <= x < 80 or 70 <= y < 74:
            return 40
        return 190 - (y - 56)  # dégradé vertical
    if y < 96:
        return 35
    # Porte : encadrement clair, vitre sombre ; murs latéraux
    if y < 120:
        if 44 <= x < 84:
            if x < 48 or x >= 80:
                return 200
            return 90
        return 45
    return 35


def png(icone, texte_pixels: set) -> bytes:
    lignes = []
    for y in range(HAUTEUR):
        ligne = bytearray([0])  # filtre None
        for x in range(LARGEUR):
            v = valeur_pixel(x, y, icone, texte_pixels)
            ligne += bytes((v, v, v, 255))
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
        + chunk(
            b"IHDR",
            struct.pack(">IIBBBBB", LARGEUR, HAUTEUR, 8, 6, 0, 0, 0),
        )
        + chunk(b"IDAT", zlib.compress(brut))
        + chunk(b"IEND", b"")
    )


def main() -> None:
    dossier = RACINE / "assets" / "textures"
    dossier.mkdir(parents=True, exist_ok=True)
    for nom, icone in ICONES.items():
        destination = dossier / f"devanture_{nom}.png"
        destination.write_bytes(png(icone, pixels_texte(TEXTES[nom])))
        print(f"généré : {destination}")


if __name__ == "__main__":
    main()

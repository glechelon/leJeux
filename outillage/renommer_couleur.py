#!/usr/bin/env python3
"""Renomme une couleur de base et ses références RON.

Usage: python3 outillage/renommer_couleur.py ANCIEN NOUVEAU [--appliquer]

Sans --appliquer, le script simule le renommage et n'écrit rien. Les valeurs
RGB/RGBA et les noms des rôles sont conservés.
"""

import argparse
import re
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
IDENTIFIANT = re.compile(r'^[a-z0-9]+(?:_[a-z0-9]+)*$')
ENTREE_COULEUR = re.compile(
    r'Couleur\(\s*nom:\s*"([^"]+)"\s*,\s*valeur:\s*\(([^)]*)\)\s*\)',
    re.DOTALL,
)
ENTREE_ROLE = re.compile(
    r'Role\(\s*nom:\s*"([^"]+)"\s*,\s*couleur:\s*"([^"]+)"\s*\)',
    re.DOTALL,
)
CHAMP_COULEUR = r'ambiant|astre_couleur|couleur|couleur_armature'


def sans_commentaires(texte):
    return re.sub(r'//[^\n]*', '', texte)


def lire(chemin):
    with chemin.open('r', encoding='utf-8', newline='') as flux:
        return flux.read()


def ecrire(chemin, texte):
    with chemin.open('w', encoding='utf-8', newline='') as flux:
        flux.write(texte)


def noms_palette(texte):
    palette = sans_commentaires(texte)
    couleurs = [m.group(1) for m in ENTREE_COULEUR.finditer(palette)]
    roles = [m.group(1) for m in ENTREE_ROLE.finditer(palette)]
    if len(couleurs) != palette.count('Couleur('):
        raise ValueError('une ou plusieurs couleurs sont illisibles')
    if len(roles) != palette.count('Role('):
        raise ValueError('un ou plusieurs rôles sont illisibles')
    return couleurs, roles


def renommer_palette(texte, ancien, nouveau):
    motif_couleur = re.compile(
        r'(\bCouleur\(\s*nom\s*:\s*")' + re.escape(ancien) + r'(")'
    )
    texte, nombre_couleurs = motif_couleur.subn(
        lambda m: m.group(1) + nouveau + m.group(2), texte
    )
    motif_role = re.compile(
        r'(\bRole\([^)]*?\bcouleur\s*:\s*")'
        + re.escape(ancien)
        + r'(")',
        re.DOTALL,
    )
    texte, nombre_roles = motif_role.subn(
        lambda m: m.group(1) + nouveau + m.group(2), texte
    )
    return texte, nombre_couleurs, nombre_roles


def renommer_references(texte, ancien, nouveau):
    motif = re.compile(
        r'(\b(?:' + CHAMP_COULEUR + r')\s*:\s*")'
        + re.escape(ancien)
        + r'(")'
    )
    return motif.subn(lambda m: m.group(1) + nouveau + m.group(2), texte)


def preparer(ancien, nouveau):
    if ancien == nouveau:
        raise ValueError('les deux noms sont identiques')
    if not IDENTIFIANT.fullmatch(nouveau):
        raise ValueError('le nouveau nom doit être en minuscules avec des underscores')

    palette_path = RACINE / 'assets' / 'palette.ron'
    texte_palette = lire(palette_path)
    couleurs, roles = noms_palette(texte_palette)
    if couleurs.count(ancien) != 1 or ancien in roles:
        raise ValueError(f'{ancien} n’est pas une couleur de base unique')
    if nouveau in couleurs or nouveau in roles:
        raise ValueError(f'le nom {nouveau} existe déjà')

    nouveau_texte, nombre_couleurs, nombre_roles = renommer_palette(
        texte_palette, ancien, nouveau
    )
    if nombre_couleurs != 1:
        raise ValueError('la couleur à renommer est illisible')
    modifications = [(palette_path, nouveau_texte)]
    nombre_references = 0
    for scene_path in sorted((RACINE / 'assets' / 'scenes').glob('*.ron')):
        texte_scene = lire(scene_path)
        nouveau_texte, nombre = renommer_references(
            texte_scene, ancien, nouveau
        )
        nombre_references += nombre
        if nombre:
            modifications.append((scene_path, nouveau_texte))
    return modifications, nombre_roles, nombre_references


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('ancien')
    parser.add_argument('nouveau')
    parser.add_argument('--appliquer', action='store_true')
    args = parser.parse_args()
    try:
        modifications, nombre_roles, nombre_references = preparer(
            args.ancien, args.nouveau
        )
    except (OSError, ValueError) as erreur:
        print(f'Erreur: {erreur}', file=sys.stderr)
        return 1

    print(f'Renommage : {args.ancien} -> {args.nouveau}')
    print(f'Palette : 1 couleur, {nombre_roles} rôle(s)')
    print(f'Scènes : {nombre_references} référence(s)')
    if not args.appliquer:
        print('Simulation seulement ; utiliser --appliquer pour écrire.')
        return 0
    for chemin, texte in modifications:
        ecrire(chemin, texte)
    print(f'{len(modifications)} fichier(s) modifié(s).')
    return 0


if __name__ == '__main__':
    sys.exit(main())

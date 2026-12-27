#!/usr/bin/env python3
"""Vérifie la cohérence technique de la palette, des rôles et des références RON."""

import re
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
CHAMP_COULEUR = re.compile(
    r'\b(ambiant|astre_couleur|couleur|couleur_armature)\s*:\s*("[^"]+"|\([^)]*\))'
)
ENTREE_PALETTE = re.compile(
    r'Couleur\(\s*nom:\s*"([^"]+)"\s*,\s*valeur:\s*\(([^)]*)\)\s*\)',
    re.DOTALL,
)
ENTREE_ROLE = re.compile(
    r'Role\(\s*nom:\s*"([^"]+)"\s*,\s*couleur:\s*"([^"]+)"\s*\)',
    re.DOTALL,
)


def sans_commentaires(texte):
    return re.sub(r'//[^\n]*', '', texte)


def nombres(texte):
    return [float(part.strip()) for part in texte.split(',')]


def ligne(texte, position):
    return texte.count('\n', 0, position) + 1


def verifier():
    erreurs = []
    avertissements = []
    palette_path = RACINE / 'assets' / 'palette.ron'
    palette_texte = sans_commentaires(palette_path.read_text())
    couleurs = {}
    roles = {}
    valeurs = {}

    for match in ENTREE_PALETTE.finditer(palette_texte):
        nom, raw_valeurs = match.groups()
        try:
            rgba = nombres(raw_valeurs)
        except ValueError:
            erreurs.append(f'palette.ron:{ligne(palette_texte, match.start())}: valeur numérique invalide pour {nom}')
            continue
        if len(rgba) != 4:
            erreurs.append(f'palette.ron:{ligne(palette_texte, match.start())}: {nom} doit contenir 4 composantes')
            continue
        if nom in couleurs:
            erreurs.append(f'palette.ron:{ligne(palette_texte, match.start())}: doublon {nom}')
            continue
        for composant in rgba:
            if not 0.0 <= composant <= 1.0:
                erreurs.append(f'palette.ron:{ligne(palette_texte, match.start())}: {nom} hors de [0, 1]')
                break
        couleurs[nom] = rgba
        valeurs.setdefault(tuple(rgba), []).append(nom)

    if len(ENTREE_PALETTE.findall(palette_texte)) != palette_texte.count('Couleur('):
        erreurs.append('palette.ron: une ou plusieurs couleurs sont illisibles')

    for match in ENTREE_ROLE.finditer(palette_texte):
        nom, cible = match.groups()
        position = f'palette.ron:{ligne(palette_texte, match.start())}'
        if nom in couleurs or nom in roles:
            erreurs.append(f'{position}: doublon de rôle ou de couleur {nom}')
            continue
        if cible not in couleurs:
            erreurs.append(f'{position}: rôle {nom} vers une couleur inconnue {cible}')
            continue
        roles[nom] = cible

    if len(ENTREE_ROLE.findall(palette_texte)) != palette_texte.count('Role('):
        erreurs.append('palette.ron: un ou plusieurs rôles sont illisibles')

    references = set()
    nombre_references = 0
    for scene_path in sorted((RACINE / 'assets' / 'scenes').glob('*.ron')):
        texte = sans_commentaires(scene_path.read_text())
        for match in CHAMP_COULEUR.finditer(texte):
            champ, raw_valeur = match.groups()
            position = f'{scene_path.relative_to(RACINE)}:{ligne(texte, match.start())}'
            if raw_valeur.startswith('"'):
                nom = raw_valeur[1:-1]
                references.add(nom)
                nombre_references += 1
                if nom not in couleurs and nom not in roles:
                    erreurs.append(f'{position}: couleur ou rôle inconnu {nom} ({champ})')
                continue
            try:
                composantes = nombres(raw_valeur.strip('()'))
            except ValueError:
                erreurs.append(f'{position}: valeur numérique invalide ({champ})')
                continue
            if len(composantes) not in (3, 4):
                erreurs.append(f'{position}: {champ} doit contenir 3 ou 4 composantes')
                continue
            if any(not 0.0 <= composante <= 1.0 for composante in composantes):
                erreurs.append(f'{position}: {champ} hors de [0, 1]')

    couleurs_utilisees = set(references)
    for nom in references:
        if nom in roles:
            couleurs_utilisees.add(roles[nom])
    for nom in sorted(set(couleurs) - couleurs_utilisees):
        avertissements.append(f'couleur inutilisée: {nom}')
    for noms in valeurs.values():
        if len(noms) > 1:
            avertissements.append(f'valeurs identiques partagées par: {", ".join(sorted(noms))}')

    print(f'Palette: {len(couleurs)} couleurs, {len(roles)} rôles, {nombre_references} références RON')
    for avertissement in avertissements:
        print(f'Avertissement: {avertissement}')
    for erreur in erreurs:
        print(f'Erreur: {erreur}', file=sys.stderr)
    if erreurs:
        print(f'VERDICT PALETTE: {len(erreurs)} erreur(s)')
        return 1
    print('VERDICT PALETTE: tout est cohérent')
    return 0


if __name__ == '__main__':
    sys.exit(verifier())

"""Petits utilitaires Python pour générer des GLB et PNG sans dépendance."""
import base64
import json
import math
import struct
import zlib


class Primitive:
    def __init__(self, materiau: int):
        self.materiau = materiau
        self.positions = []
        self.normales = []
        self.uvs = []
        self.indices = []

    def sommet(self, position, normale, uv=(0.0, 0.0)) -> int:
        self.positions.append(tuple(position))
        self.normales.append(tuple(normale))
        self.uvs.append(tuple(uv))
        return len(self.positions) - 1


def hashr(x: int, y: int, salt: int = 0) -> float:
    valeur = (x * 374761393 + y * 668265263 + salt * 1442695041) & 0xFFFFFFFF
    valeur = ((valeur ^ (valeur >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((valeur ^ (valeur >> 16)) & 0xFFFF) / 65535.0


def ajouter_box(primitive: Primitive, centre, dimensions) -> None:
    demi = [v * 0.5 for v in dimensions]
    faces = [
        ((1, 0, 0), (0, 0, 1), (0, 1, 0)),
        ((-1, 0, 0), (0, 0, -1), (0, 1, 0)),
        ((0, 1, 0), (1, 0, 0), (0, 0, -1)),
        ((0, -1, 0), (1, 0, 0), (0, 0, 1)),
        ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
        ((0, 0, -1), (-1, 0, 0), (0, 1, 0)),
    ]
    for normale, tangente_u, tangente_v in faces:
        base = len(primitive.positions)
        for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            position = tuple(
                centre[i]
                + normale[i] * demi[i]
                + tangente_u[i] * du * demi[i]
                + tangente_v[i] * dv * demi[i]
                for i in range(3)
            )
            uv = ((du + 1) * 0.5, (1 - dv) * 0.5)
            primitive.sommet(position, normale, uv)
        primitive.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3])


def ajouter_face(primitive: Primitive, sommets, normale) -> None:
    base = len(primitive.positions)
    for position in sommets:
        primitive.sommet(position, normale)
    primitive.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3])


def ajouter_cabine(primitive: Primitive) -> None:
    bas = [(-0.75, 0.1, -1.2), (0.75, 0.1, -1.2), (0.75, 0.1, 0.8), (-0.75, 0.1, 0.8)]
    haut = [(-0.62, 0.65, -0.85), (0.62, 0.65, -0.85), (0.62, 0.65, 0.45), (-0.62, 0.65, 0.45)]
    ajouter_face(primitive, [bas[0], bas[3], bas[2], bas[1]], (0, -1, 0))
    ajouter_face(primitive, [haut[0], haut[1], haut[2], haut[3]], (0, 1, 0))
    ajouter_face(primitive, [bas[3], bas[2], haut[2], haut[3]], (0, 0, 1))
    ajouter_face(primitive, [bas[0], haut[0], haut[1], bas[1]], (0, 0, -1))
    ajouter_face(primitive, [bas[0], bas[3], haut[3], haut[0]], (-1, 0, 0))
    ajouter_face(primitive, [bas[1], haut[1], haut[2], bas[2]], (1, 0, 0))


def ajouter_cylindre_x(
    primitive: Primitive, centre, rayon: float, largeur: float, segments: int = 24
) -> None:
    cx, cy, cz = centre
    base = len(primitive.positions)
    for cote in (-1, 1):
        x = cx + cote * largeur * 0.5
        for i in range(segments):
            angle = 2 * math.pi * i / segments
            normale = (0, math.cos(angle), math.sin(angle))
            primitive.sommet(
                (x, cy + rayon * normale[1], cz + rayon * normale[2]),
                normale,
                (i / segments, (cote + 1) * 0.5),
            )
    for i in range(segments):
        suivant = (i + 1) % segments
        primitive.indices.extend(
            [base + i, base + suivant, base + segments + suivant,
             base + i, base + segments + suivant, base + segments + i]
        )

    for cote in (-1, 1):
        x = cx + cote * largeur * 0.5
        centre_cap = primitive.sommet((x, cy, cz), (cote, 0, 0))
        base_cap = len(primitive.positions)
        for i in range(segments):
            angle = 2 * math.pi * i / segments
            primitive.sommet(
                (x, cy + rayon * math.cos(angle), cz + rayon * math.sin(angle)),
                (cote, 0, 0),
            )
        for i in range(segments):
            suivant = (i + 1) % segments
            primitive.indices.extend([centre_cap, base_cap + i, base_cap + suivant])


def normaliser(vecteur):
    longueur = math.sqrt(sum(v * v for v in vecteur))
    return tuple(v / longueur for v in vecteur)


def produit_vectoriel(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def ajouter_tube(primitive: Primitive, debut, fin, rayon: float, segments: int = 6) -> None:
    direction = normaliser(tuple(fin[i] - debut[i] for i in range(3)))
    reference = (0, 0, 1) if abs(direction[2]) < 0.9 else (0, 1, 0)
    cote_u = normaliser(produit_vectoriel(direction, reference))
    cote_v = normaliser(produit_vectoriel(direction, cote_u))
    base = len(primitive.positions)
    for extremite, point in enumerate((debut, fin)):
        for i in range(segments):
            angle = 2 * math.pi * i / segments
            radiale = tuple(
                cote_u[j] * math.cos(angle) + cote_v[j] * math.sin(angle)
                for j in range(3)
            )
            position = tuple(point[j] + rayon * radiale[j] for j in range(3))
            primitive.sommet(position, radiale, (i / segments, extremite))
    for i in range(segments):
        suivant = (i + 1) % segments
        primitive.indices.extend(
            [base + i, base + suivant, base + segments + suivant,
             base + i, base + segments + suivant, base + segments + i]
        )


def encoder_png(largeur: int, hauteur: int, pixel) -> bytes:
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


def image_data_uri(donnees: bytes) -> str:
    return "data:image/png;base64," + base64.b64encode(donnees).decode()


def construire_glb(primitives, materiaux, images=None, textures=None, racine=None) -> bytes:
    if racine is None:
        racine = {"primitives": primitives}

    binaire = bytearray()
    buffer_views = []
    accessors = []
    meshes = []
    nodes = []

    def ajouter_primitive(primitive):
        vues = {}
        for nom, valeurs, format_, type_acces, target in (
            ("positions", primitive.positions, "<3f", "VEC3", 34962),
            ("normales", primitive.normales, "<3f", "VEC3", 34962),
            ("uvs", primitive.uvs, "<2f", "VEC2", 34962),
            ("indices", primitive.indices, "<I", "SCALAR", 34963),
        ):
            brut = b"".join(
                struct.pack(format_, *v) if isinstance(v, tuple) else struct.pack(format_, v)
                for v in valeurs
            )
            offset = len(binaire)
            binaire.extend(brut)
            buffer_views.append({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": len(brut),
                "target": target,
            })
            vues[nom] = len(buffer_views) - 1

        minimum = [min(p[i] for p in primitive.positions) for i in range(3)]
        maximum = [max(p[i] for p in primitive.positions) for i in range(3)]
        indice_positions = len(accessors)
        accessors.append({"bufferView": vues["positions"], "componentType": 5126, "count": len(primitive.positions), "type": "VEC3", "min": minimum, "max": maximum})
        indice_normales = len(accessors)
        accessors.append({"bufferView": vues["normales"], "componentType": 5126, "count": len(primitive.normales), "type": "VEC3"})
        indice_uvs = len(accessors)
        accessors.append({"bufferView": vues["uvs"], "componentType": 5126, "count": len(primitive.uvs), "type": "VEC2"})
        indice_indices = len(accessors)
        accessors.append({"bufferView": vues["indices"], "componentType": 5125, "count": len(primitive.indices), "type": "SCALAR"})
        return {
            "attributes": {"POSITION": indice_positions, "NORMAL": indice_normales, "TEXCOORD_0": indice_uvs},
            "indices": indice_indices,
            "material": primitive.materiau,
        }

    def ajouter_noeud(noeud):
        indice = len(nodes)
        nodes.append({})
        resultat = {}
        if "nom" in noeud:
            resultat["name"] = noeud["nom"]
        for cle in ("translation", "rotation", "scale"):
            if cle in noeud:
                resultat[cle] = noeud[cle]

        parties = [p for p in noeud.get("primitives", []) if p.positions]
        if parties:
            resultat["mesh"] = len(meshes)
            meshes.append({"primitives": [ajouter_primitive(p) for p in parties]})

        enfants = [ajouter_noeud(enfant) for enfant in noeud.get("enfants", [])]
        if enfants:
            resultat["children"] = enfants
        nodes[indice] = resultat
        return indice

    racine_indice = ajouter_noeud(racine)
    binaire.extend(b"\0" * ((-len(binaire)) % 4))
    document = {
        "asset": {"version": "2.0", "generator": "leJeux - glb_utils.py"},
        "scene": 0,
        "scenes": [{"nodes": [racine_indice]}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": materiaux,
        "buffers": [{"byteLength": len(binaire)}],
        "bufferViews": buffer_views,
        "accessors": accessors,
    }
    if images is not None:
        document["images"] = images
    if textures is not None:
        document["textures"] = textures
        document["samplers"] = [{"magFilter": 9729, "minFilter": 9729, "wrapS": 33071, "wrapT": 33071}]

    json_brut = json.dumps(document, separators=(",", ":")).encode()
    json_brut += b" " * ((-len(json_brut)) % 4)
    longueur_totale = 12 + 8 + len(json_brut) + 8 + len(binaire)
    return b"".join([
        struct.pack("<III", 0x46546C67, 2, longueur_totale),
        struct.pack("<II", len(json_brut), 0x4E4F534A), json_brut,
        struct.pack("<II", len(binaire), 0x004E4942), bytes(binaire),
    ])

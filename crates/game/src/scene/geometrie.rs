use glam::Vec3;

use engine::graphique::Sommet;

pub(crate) fn geometrie_cube(dimensions: Vec3, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let demi = dimensions * 0.5;
    let faces = [
        (Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
    ];

    let mut sommets = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (normale, tangente_u, tangente_v) in faces {
        let centre = normale * demi;
        for (du, dv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let position = centre + tangente_u * (du * demi) + tangente_v * (dv * demi);
            let uv = [(du + 1.0) * 0.5, (1.0 - dv) * 0.5];
            sommets.push(Sommet::nouveau(position, normale, couleur, uv));
        }
        let base = (sommets.len() - 4) as u16;
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (sommets, indices)
}

/// Quad vertical orienté +Z, UV de 0 à 1 : v=0 en haut (l'enseigne de la
/// texture est en haut de l'image). Utilisé pour les devantures texturées.
pub(crate) fn geometrie_quad_facade(
    largeur: f32,
    hauteur: f32,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let (mx, my) = (largeur * 0.5, hauteur * 0.5);
    let positions = [
        Vec3::new(-mx, -my, 0.0),
        Vec3::new(mx, -my, 0.0),
        Vec3::new(mx, my, 0.0),
        Vec3::new(-mx, my, 0.0),
    ];
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let sommets = positions
        .into_iter()
        .zip(uvs)
        .map(|(position, uv)| Sommet::nouveau(position, Vec3::Z, couleur, uv))
        .collect();
    (sommets, vec![0, 1, 2, 0, 2, 3])
}

pub(crate) fn geometrie_plan(
    largeur: f32,
    profondeur: f32,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let demi_largeur = largeur / 2.0;
    let demi_profondeur = profondeur / 2.0;
    let sommets = vec![
        Sommet::nouveau(
            Vec3::new(-demi_largeur, 0.0, -demi_profondeur),
            Vec3::Y,
            couleur,
            [0.0, 0.0],
        ),
        Sommet::nouveau(
            Vec3::new(demi_largeur, 0.0, -demi_profondeur),
            Vec3::Y,
            couleur,
            [1.0, 0.0],
        ),
        Sommet::nouveau(
            Vec3::new(demi_largeur, 0.0, demi_profondeur),
            Vec3::Y,
            couleur,
            [1.0, 1.0],
        ),
        Sommet::nouveau(
            Vec3::new(-demi_largeur, 0.0, demi_profondeur),
            Vec3::Y,
            couleur,
            [0.0, 1.0],
        ),
    ];
    let indices = vec![0, 1, 2, 0, 2, 3];
    (sommets, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_geometries_procedurales_ont_des_uv() {
        let (cube, _) = geometrie_cube(Vec3::ONE, [1.0; 4]);
        assert_eq!(cube[0].uv, [0.0, 1.0]);
        assert_eq!(cube[2].uv, [1.0, 0.0]);
        let (plan, _) = geometrie_plan(2.0, 4.0, [1.0; 4]);
        assert_eq!(plan[0].uv, [0.0, 0.0]);
        assert_eq!(plan[2].uv, [1.0, 1.0]);
    }
}

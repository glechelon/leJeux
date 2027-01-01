use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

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

fn geometrie_cone(
    rayon: f32,
    hauteur: f32,
    segments: usize,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::with_capacity(segments * 3);
    let mut indices = Vec::with_capacity(segments * 3);
    for segment in 0..segments {
        let angle_a = segment as f32 * TAU / segments as f32;
        let angle_b = (segment + 1) as f32 * TAU / segments as f32;
        let base_a = Vec3::new(rayon * angle_a.cos(), 0.0, rayon * angle_a.sin());
        let base_b = Vec3::new(rayon * angle_b.cos(), 0.0, rayon * angle_b.sin());
        let pointe = Vec3::new(0.0, hauteur, 0.0);
        let normale = (pointe - base_a).cross(base_b - base_a).normalize();
        let base = sommets.len() as u16;
        for (position, uv) in [
            (base_a, [0.0, 0.0]),
            (base_b, [1.0, 0.0]),
            (pointe, [0.5, 1.0]),
        ] {
            sommets.push(Sommet::nouveau(position, normale, couleur, uv));
        }
        indices.extend([base, base + 2, base + 1]);
    }
    (sommets, indices)
}

pub(crate) fn geometrie_touffe(dimensions: Vec3, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::with_capacity(45);
    let mut indices = Vec::with_capacity(45);
    let cones = [
        (
            Vec3::new(-dimensions.x * 0.22, 0.0, 0.0),
            dimensions.y * 0.85,
        ),
        (
            Vec3::new(dimensions.x * 0.22, 0.0, dimensions.z * 0.12),
            dimensions.y,
        ),
        (
            Vec3::new(0.0, 0.0, -dimensions.z * 0.22),
            dimensions.y * 0.7,
        ),
    ];
    for (decalage, hauteur) in cones {
        let (cone_sommets, cone_indices) = geometrie_cone(dimensions.x * 0.22, hauteur, 5, couleur);
        let base = sommets.len() as u16;
        sommets.extend(cone_sommets.into_iter().map(|mut sommet| {
            sommet.position[0] += decalage.x;
            sommet.position[1] += decalage.y;
            sommet.position[2] += decalage.z;
            sommet
        }));
        indices.extend(cone_indices.into_iter().map(|index| index + base));
    }
    (sommets, indices)
}

pub(crate) fn geometrie_exclamation(taille: f32, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let epaisseur = taille * 0.35;
    let (mut sommets, mut indices) =
        geometrie_cube(Vec3::new(epaisseur, taille, epaisseur), couleur);
    for sommet in &mut sommets {
        sommet.position[1] += taille * 0.65;
    }
    let (point_sommets, point_indices) = geometrie_cube(Vec3::splat(epaisseur), couleur);
    let base = sommets.len() as u16;
    sommets.extend(point_sommets.into_iter().map(|mut sommet| {
        sommet.position[1] -= taille * 0.45;
        sommet
    }));
    indices.extend(point_indices.into_iter().map(|index| index + base));
    (sommets, indices)
}

pub(crate) fn geometrie_fleche(taille: f32, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::new();
    let mut indices = Vec::new();
    let (cube_sommets, cube_indices) = geometrie_cube(
        Vec3::new(taille * 0.22, taille * 0.7, taille * 0.22),
        couleur,
    );
    ajouter_geometrie(
        &mut sommets,
        &mut indices,
        cube_sommets,
        cube_indices,
        Mat4::from_translation(Vec3::new(0.0, taille * 0.55, 0.0)),
    );
    let (cone_sommets, cone_indices) = geometrie_cone(taille * 0.35, taille * 0.45, 4, couleur);
    ajouter_geometrie(
        &mut sommets,
        &mut indices,
        cone_sommets,
        cone_indices,
        Mat4::from_translation(Vec3::new(0.0, taille * 0.2, 0.0))
            * Mat4::from_rotation_z(std::f32::consts::PI),
    );
    (sommets, indices)
}

pub(crate) fn geometrie_coche(taille: f32, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::new();
    let mut indices = Vec::new();
    let (court_sommets, court_indices) = geometrie_cube(
        Vec3::new(taille * 0.22, taille * 0.5, taille * 0.22),
        couleur,
    );
    ajouter_geometrie(
        &mut sommets,
        &mut indices,
        court_sommets,
        court_indices,
        Mat4::from_translation(Vec3::new(-taille * 0.18, taille * 0.05, 0.0))
            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4),
    );
    let (long_sommets, long_indices) = geometrie_cube(
        Vec3::new(taille * 0.22, taille * 0.7, taille * 0.22),
        couleur,
    );
    ajouter_geometrie(
        &mut sommets,
        &mut indices,
        long_sommets,
        long_indices,
        Mat4::from_translation(Vec3::new(taille * 0.18, taille * 0.25, 0.0))
            * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_4),
    );
    (sommets, indices)
}

fn ajouter_geometrie(
    sommets: &mut Vec<Sommet>,
    indices: &mut Vec<u16>,
    mut nouveaux_sommets: Vec<Sommet>,
    nouveaux_indices: Vec<u16>,
    transformation: Mat4,
) {
    for sommet in &mut nouveaux_sommets {
        sommet.position = transformation
            .transform_point3(Vec3::from(sommet.position))
            .to_array();
        sommet.normale = transformation
            .transform_vector3(Vec3::from(sommet.normale))
            .normalize()
            .to_array();
    }
    let base = sommets.len() as u16;
    sommets.extend(nouveaux_sommets);
    indices.extend(nouveaux_indices.into_iter().map(|index| index + base));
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

pub(crate) struct ParticuleGeometrie {
    pub position: Vec3,
    pub phase: f32,
    pub sommets: Vec<Sommet>,
    pub indices: Vec<u16>,
}

pub(crate) fn geometrie_nuage_particules(
    centre: Vec3,
    rayon: f32,
    hauteur: f32,
    nombre: usize,
    taille_particule: f32,
    couleur: [f32; 4],
) -> Vec<ParticuleGeometrie> {
    (0..nombre)
        .map(|index| {
            let angle = index as f32 * 2.399_963;
            let rayon_particule = rayon * (0.25 + 0.75 * (index % 5) as f32 / 4.0);
            let fraction_hauteur = (index % 7) as f32 / 6.0;
            let position = centre
                + Vec3::new(
                    angle.cos() * rayon_particule,
                    hauteur * (0.15 + 0.8 * fraction_hauteur),
                    angle.sin() * rayon_particule,
                );
            let (sommets, indices) = geometrie_cube(Vec3::splat(taille_particule), couleur);
            ParticuleGeometrie {
                position,
                phase: index as f32 * 0.73,
                sommets,
                indices,
            }
        })
        .collect()
}

pub(crate) fn geometrie_anneau(
    rayon_interieur: f32,
    rayon_exterieur: f32,
    segments: usize,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::with_capacity(segments * 6);
    let mut indices = Vec::with_capacity(segments * 6);
    for segment in 0..segments {
        let angle_a = segment as f32 * TAU / segments as f32;
        let angle_b = (segment + 1) as f32 * TAU / segments as f32;
        let point =
            |rayon: f32, angle: f32| Vec3::new(rayon * angle.cos(), 0.0, rayon * angle.sin());
        let interieur_a = point(rayon_interieur, angle_a);
        let interieur_b = point(rayon_interieur, angle_b);
        let exterieur_a = point(rayon_exterieur, angle_a);
        let exterieur_b = point(rayon_exterieur, angle_b);
        let base = sommets.len() as u16;
        for position in [
            interieur_a,
            exterieur_b,
            exterieur_a,
            interieur_a,
            interieur_b,
            exterieur_b,
        ] {
            sommets.push(Sommet::nouveau(position, Vec3::Y, couleur, [0.0, 0.0]));
        }
        indices.extend([base, base + 1, base + 2, base + 3, base + 4, base + 5]);
    }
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

    #[test]
    fn les_cones_ont_des_normales_coherentes_avec_leur_enroulement() {
        let (sommets, indices) =
            geometrie_touffe(Vec3::new(0.28, 0.38, 0.28), [0.2, 0.6, 0.2, 1.0]);
        for triangle in indices.chunks_exact(3) {
            let a = Vec3::from(sommets[triangle[0] as usize].position);
            let b = Vec3::from(sommets[triangle[1] as usize].position);
            let c = Vec3::from(sommets[triangle[2] as usize].position);
            let normale_geometrique = (b - a).cross(c - a).normalize();
            let normale_stockee = Vec3::from(sommets[triangle[0] as usize].normale);
            assert!(normale_geometrique.dot(normale_stockee) > 0.99);
        }
    }

    #[test]
    fn la_touffe_est_ancree_a_son_base() {
        let (sommets, indices) = geometrie_touffe(Vec3::new(0.8, 0.5, 0.8), [0.2, 0.6, 0.2, 1.0]);
        assert_eq!(sommets.len(), 45);
        assert_eq!(indices.len(), 45);
        assert!(sommets.iter().all(|sommet| sommet.position[1] >= 0.0));
        assert!(sommets
            .iter()
            .any(|sommet| (sommet.position[1] - 0.5).abs() < 1e-6));
    }

    #[test]
    fn la_fleche_et_la_coche_sont_des_geometries_visibles() {
        let (fleche, indices_fleche) = geometrie_fleche(0.22, [0.2, 1.0, 0.2, 1.0]);
        assert!(!fleche.is_empty());
        assert!(!indices_fleche.is_empty());
        assert!(fleche.iter().any(|sommet| sommet.position[1] < 0.0));

        let (coche, indices_coche) = geometrie_coche(0.22, [0.2, 1.0, 0.2, 1.0]);
        assert!(!coche.is_empty());
        assert!(!indices_coche.is_empty());
        assert!(coche.iter().all(|sommet| sommet.position[2].abs() > 0.0));
    }

    #[test]
    fn lexclamation_a_une_barre_et_un_point_separes() {
        let (sommets, indices) = geometrie_exclamation(0.22, [1.0; 4]);
        assert_eq!(sommets.len(), 48);
        assert_eq!(indices.len(), 72);
        let barre_min = sommets[..24]
            .iter()
            .map(|sommet| sommet.position[1])
            .fold(f32::INFINITY, f32::min);
        let point_max = sommets[24..]
            .iter()
            .map(|sommet| sommet.position[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(barre_min > point_max);
    }

    #[test]
    fn le_nuage_de_particules_respecte_ses_dimensions() {
        let particules =
            geometrie_nuage_particules(Vec3::ZERO, 0.5, 1.4, 10, 0.06, [0.1, 0.8, 1.0, 1.0]);
        assert_eq!(particules.len(), 10);
        for particule in particules {
            let distance_horizontale =
                Vec3::new(particule.position.x, 0.0, particule.position.z).length();
            assert!(distance_horizontale <= 0.5);
            assert!((0.0..=1.4).contains(&particule.position.y));
            assert_eq!(particule.sommets.len(), 24);
            assert_eq!(particule.indices.len(), 36);
        }
    }

    #[test]
    fn lanneau_est_horizontal_et_ses_triangles_regardent_le_haut() {
        let (sommets, indices) = geometrie_anneau(0.8, 1.0, 8, [0.1, 0.8, 1.0, 1.0]);
        assert_eq!(sommets.len(), 48);
        assert_eq!(indices.len(), 48);
        assert!(sommets.iter().all(|sommet| sommet.position[1] == 0.0));
        for triangle in indices.chunks_exact(3) {
            let a = Vec3::from(sommets[triangle[0] as usize].position);
            let b = Vec3::from(sommets[triangle[1] as usize].position);
            let c = Vec3::from(sommets[triangle[2] as usize].position);
            assert!((b - a).cross(c - a).normalize().y > 0.99);
        }
    }
}

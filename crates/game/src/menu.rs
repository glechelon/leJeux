use std::f32::consts::{PI, TAU};

use engine::graphique::{Ambiance, Dispositions, Maillage, Sommet};
use glam::{Mat4, Quat, Vec3};

use crate::scene::geometrie::{geometrie_cube, geometrie_plan};

pub struct Menu {
    statique: Maillage,
    rotor: Maillage,
    bulle: Maillage,
    ambiance: Ambiance,
    temps: f32,
}

impl Menu {
    pub fn nouveau(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
    ) -> Self {
        let mut statique = GeometrieMenu::default();
        statique.plan(
            Vec3::new(0.0, -0.08, 0.0),
            18.0,
            18.0,
            [0.55, 0.38, 0.20, 1.0],
        );
        statique.disque(5.0, 32, [0.20, 0.38, 0.20, 1.0]);
        statique.plan(
            Vec3::new(-1.25, 0.01, 1.80),
            2.8,
            1.5,
            [0.48, 0.32, 0.14, 1.0],
        );
        for rangee in 0..3 {
            for colonne in 0..4 {
                statique.cube(
                    Vec3::new(
                        -2.15 + colonne as f32 * 0.58,
                        0.12,
                        1.25 + rangee as f32 * 0.45,
                    ),
                    Vec3::new(0.28, 0.18, 0.18),
                    [0.35, 0.65, 0.22, 1.0],
                );
            }
        }

        statique.cube(
            Vec3::new(-0.8, 0.8, 0.0),
            Vec3::new(1.8, 1.6, 1.4),
            [0.88, 0.76, 0.52, 1.0],
        );
        statique.toit(
            Vec3::new(-0.8, 1.6, 0.0),
            2.1,
            0.8,
            1.7,
            [0.55, 0.20, 0.16, 1.0],
        );
        statique.cube(
            Vec3::new(-0.8, 0.45, 0.72),
            Vec3::new(0.42, 0.9, 0.06),
            [0.30, 0.18, 0.10, 1.0],
        );
        for x in [-1.25, -0.35] {
            statique.cube(
                Vec3::new(x, 1.0, 0.72),
                Vec3::new(0.32, 0.38, 0.06),
                [0.25, 0.65, 0.85, 1.0],
            );
        }
        statique.cube(
            Vec3::new(0.12, 1.0, 0.0),
            Vec3::new(0.06, 0.45, 0.5),
            [0.25, 0.65, 0.85, 1.0],
        );
        for x in [-1.15, -0.45] {
            let (sommets, indices) =
                geometrie_cube(Vec3::new(0.62, 0.06, 0.52), [0.12, 0.35, 0.75, 1.0]);
            statique.ajouter(
                sommets,
                indices,
                Mat4::from_translation(Vec3::new(x, 2.12, 0.42)) * Mat4::from_rotation_x(0.75),
            );
        }

        statique.cube(
            Vec3::new(2.0, 1.3, -0.4),
            Vec3::new(0.18, 2.6, 0.18),
            [0.72, 0.78, 0.80, 1.0],
        );
        statique.cube(
            Vec3::new(2.0, 2.65, -0.20),
            Vec3::new(0.42, 0.26, 0.55),
            [0.82, 0.86, 0.88, 1.0],
        );

        for (position, taille) in [
            (Vec3::new(-4.0, 0.65, -2.0), Vec3::new(0.22, 1.3, 0.22)),
            (Vec3::new(4.0, 0.55, 2.0), Vec3::new(0.20, 1.1, 0.20)),
        ] {
            statique.cube(position, taille, [0.35, 0.22, 0.12, 1.0]);
            statique.pyramide(
                position + Vec3::Y * (taille.y * 0.5),
                1.0,
                1.3,
                1.0,
                [0.20, 0.55, 0.25, 1.0],
            );
        }
        statique.cube(
            Vec3::new(3.7, 0.16, -2.3),
            Vec3::new(0.65, 0.35, 0.5),
            [0.45, 0.48, 0.50, 1.0],
        );

        let rayon_dome = 5.5;
        let segments_dome = 12;
        let anneaux_dome = 4;
        let couleur_armature = [0.12, 0.32, 0.65, 1.0];
        for longitude in 0..6 {
            let theta = TAU * longitude as f32 / 6.0;
            for segment in 0..anneaux_dome {
                let phi_debut = PI * 0.5 * segment as f32 / anneaux_dome as f32;
                let phi_fin = PI * 0.5 * (segment + 1) as f32 / anneaux_dome as f32;
                statique.barre(
                    point_dome(rayon_dome, phi_debut, theta),
                    point_dome(rayon_dome, phi_fin, theta),
                    0.045,
                    couleur_armature,
                );
            }
        }
        for anneau in [anneaux_dome / 2, anneaux_dome] {
            let phi = PI * 0.5 * anneau as f32 / anneaux_dome as f32;
            for segment in 0..segments_dome {
                let theta_debut = TAU * segment as f32 / segments_dome as f32;
                let theta_fin = TAU * (segment + 1) as f32 / segments_dome as f32;
                statique.barre(
                    point_dome(rayon_dome, phi, theta_debut),
                    point_dome(rayon_dome, phi, theta_fin),
                    0.045,
                    couleur_armature,
                );
            }
        }

        let statique = Maillage::nouveau(
            device,
            queue,
            dispositions,
            &statique.sommets,
            &statique.indices,
            None,
        );

        let mut geometrie_rotor = GeometrieMenu::default();
        for angle in [0.0, TAU / 3.0, TAU * 2.0 / 3.0] {
            let (sommets, indices) =
                geometrie_cube(Vec3::new(0.14, 1.15, 0.10), [0.90, 0.92, 0.88, 1.0]);
            geometrie_rotor.ajouter(
                sommets,
                indices,
                Mat4::from_rotation_z(angle) * Mat4::from_translation(Vec3::new(0.0, 0.60, 0.0)),
            );
        }
        geometrie_rotor.cube(
            Vec3::ZERO,
            Vec3::new(0.28, 0.28, 0.28),
            [0.65, 0.72, 0.75, 1.0],
        );
        let rotor = Maillage::nouveau(
            device,
            queue,
            dispositions,
            &geometrie_rotor.sommets,
            &geometrie_rotor.indices,
            None,
        );

        let mut geometrie_bulle = GeometrieMenu::default();
        let (sommets_bulle, indices_bulle) = geometrie_dome(
            rayon_dome,
            segments_dome,
            anneaux_dome,
            [0.35, 0.75, 1.0, 0.22],
        );
        geometrie_bulle.ajouter(sommets_bulle, indices_bulle, Mat4::IDENTITY);
        let bulle = Maillage::nouveau(
            device,
            queue,
            dispositions,
            &geometrie_bulle.sommets,
            &geometrie_bulle.indices,
            None,
        );
        bulle.definir_emission(queue, true);
        bulle.definir_contour(queue, false);

        Self {
            statique,
            rotor,
            bulle,
            ambiance: Ambiance {
                ambiant: [0.55, 0.65, 0.55],
                direction_astre: [0.5, 1.0, 0.3],
                couleur_astre: [1.0, 0.95, 0.80],
                ponctuelles: Vec::new(),
                jour: true,
            },
            temps: 0.0,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32) {
        self.temps += dt.max(0.0);
    }

    pub fn cible(&self) -> Vec3 {
        Vec3::new(0.0, 2.0, 0.0)
    }

    pub fn ambiance(&self) -> &Ambiance {
        &self.ambiance
    }

    pub fn maillages(&self) -> Vec<(&Maillage, Mat4)> {
        vec![
            (&self.statique, Mat4::IDENTITY),
            (
                &self.rotor,
                Mat4::from_translation(position_rotor())
                    * Mat4::from_rotation_z(angle_rotor(self.temps)),
            ),
            (&self.bulle, Mat4::from_translation(centre_bulle())),
        ]
    }
}

fn position_rotor() -> Vec3 {
    Vec3::new(2.0, 2.65, 0.10)
}

fn centre_bulle() -> Vec3 {
    Vec3::ZERO
}

fn angle_rotor(temps: f32) -> f32 {
    temps * 1.3
}

#[derive(Default)]
struct GeometrieMenu {
    sommets: Vec<Sommet>,
    indices: Vec<u16>,
}

impl GeometrieMenu {
    fn ajouter(&mut self, sommets: Vec<Sommet>, indices: Vec<u16>, transformation: Mat4) {
        let base = self.sommets.len() as u16;
        for mut sommet in sommets {
            sommet.position = transformation
                .transform_point3(Vec3::from(sommet.position))
                .to_array();
            sommet.normale = transformation
                .transform_vector3(Vec3::from(sommet.normale))
                .normalize_or_zero()
                .to_array();
            self.sommets.push(sommet);
        }
        self.indices
            .extend(indices.into_iter().map(|index| index + base));
    }

    fn cube(&mut self, centre: Vec3, dimensions: Vec3, couleur: [f32; 4]) {
        let (sommets, indices) = geometrie_cube(dimensions, couleur);
        self.ajouter(sommets, indices, Mat4::from_translation(centre));
    }

    fn plan(&mut self, centre: Vec3, largeur: f32, profondeur: f32, couleur: [f32; 4]) {
        let (sommets, indices) = geometrie_plan(largeur, profondeur, couleur);
        self.ajouter(sommets, indices, Mat4::from_translation(centre));
    }

    fn disque(&mut self, rayon: f32, segments: usize, couleur: [f32; 4]) {
        let (sommets, indices) = geometrie_disque(rayon, segments, couleur);
        self.ajouter(sommets, indices, Mat4::IDENTITY);
    }

    fn pyramide(
        &mut self,
        centre: Vec3,
        largeur: f32,
        hauteur: f32,
        profondeur: f32,
        couleur: [f32; 4],
    ) {
        let (sommets, indices) = geometrie_pyramide(largeur, hauteur, profondeur, couleur);
        self.ajouter(sommets, indices, Mat4::from_translation(centre));
    }

    fn toit(
        &mut self,
        centre: Vec3,
        largeur: f32,
        hauteur: f32,
        profondeur: f32,
        couleur: [f32; 4],
    ) {
        let (sommets, indices) = geometrie_toit(largeur, hauteur, profondeur, couleur);
        self.ajouter(sommets, indices, Mat4::from_translation(centre));
    }

    fn barre(&mut self, debut: Vec3, fin: Vec3, epaisseur: f32, couleur: [f32; 4]) {
        let direction = fin - debut;
        let longueur = direction.length();
        if longueur < 0.0001 {
            return;
        }
        let rotation = Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, direction / longueur));
        let (sommets, indices) = geometrie_cube(Vec3::new(epaisseur, longueur, epaisseur), couleur);
        self.ajouter(
            sommets,
            indices,
            Mat4::from_translation((debut + fin) * 0.5) * rotation,
        );
    }
}

fn geometrie_disque(rayon: f32, segments: usize, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = vec![Sommet::nouveau(Vec3::ZERO, Vec3::Y, couleur, [0.5, 0.5])];
    for segment in 0..segments {
        let theta = TAU * segment as f32 / segments as f32;
        let position = Vec3::new(rayon * theta.cos(), 0.0, rayon * theta.sin());
        sommets.push(Sommet::nouveau(
            position,
            Vec3::Y,
            couleur,
            [0.5 + 0.5 * theta.cos(), 0.5 + 0.5 * theta.sin()],
        ));
    }
    let mut indices = Vec::with_capacity(segments * 3);
    for segment in 0..segments {
        let courant = (segment + 1) as u16;
        let suivant = ((segment + 1) % segments + 1) as u16;
        indices.extend([0, suivant, courant]);
    }
    (sommets, indices)
}

fn geometrie_toit(
    largeur: f32,
    hauteur: f32,
    profondeur: f32,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let x = largeur * 0.5;
    let z = profondeur * 0.5;
    let crete_gauche = Vec3::new(-x, hauteur, 0.0);
    let crete_droite = Vec3::new(x, hauteur, 0.0);
    let avant_gauche = Vec3::new(-x, 0.0, z);
    let avant_droite = Vec3::new(x, 0.0, z);
    let arriere_gauche = Vec3::new(-x, 0.0, -z);
    let arriere_droite = Vec3::new(x, 0.0, -z);
    let mut sommets = Vec::new();
    let mut indices = Vec::new();
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        crete_gauche,
        avant_gauche,
        avant_droite,
        couleur,
    );
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        crete_gauche,
        avant_droite,
        crete_droite,
        couleur,
    );
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        crete_droite,
        arriere_droite,
        arriere_gauche,
        couleur,
    );
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        crete_droite,
        arriere_gauche,
        crete_gauche,
        couleur,
    );
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        avant_droite,
        arriere_droite,
        crete_droite,
        couleur,
    );
    ajouter_triangle(
        &mut sommets,
        &mut indices,
        arriere_gauche,
        avant_gauche,
        crete_gauche,
        couleur,
    );
    (sommets, indices)
}

fn point_dome(rayon: f32, phi: f32, theta: f32) -> Vec3 {
    Vec3::new(
        rayon * phi.sin() * theta.cos(),
        rayon * phi.cos(),
        rayon * phi.sin() * theta.sin(),
    )
}

fn geometrie_pyramide(
    largeur: f32,
    hauteur: f32,
    profondeur: f32,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let x = largeur * 0.5;
    let z = profondeur * 0.5;
    let a = Vec3::new(-x, 0.0, -z);
    let b = Vec3::new(x, 0.0, -z);
    let c = Vec3::new(x, 0.0, z);
    let d = Vec3::new(-x, 0.0, z);
    let sommet = Vec3::new(0.0, hauteur, 0.0);
    let mut sommets = Vec::new();
    let mut indices = Vec::new();
    for (debut, fin) in [(a, b), (b, c), (c, d), (d, a)] {
        ajouter_triangle(&mut sommets, &mut indices, debut, sommet, fin, couleur);
    }
    ajouter_triangle(&mut sommets, &mut indices, a, b, c, couleur);
    ajouter_triangle(&mut sommets, &mut indices, a, c, d, couleur);
    (sommets, indices)
}

fn ajouter_triangle(
    sommets: &mut Vec<Sommet>,
    indices: &mut Vec<u16>,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    couleur: [f32; 4],
) {
    let base = sommets.len() as u16;
    let normale = (b - a).cross(c - a).normalize();
    for (position, uv) in [(a, [0.0, 0.0]), (b, [1.0, 0.0]), (c, [0.5, 1.0])] {
        sommets.push(Sommet::nouveau(position, normale, couleur, uv));
    }
    indices.extend([base, base + 1, base + 2]);
}

fn geometrie_dome(
    rayon: f32,
    segments: usize,
    anneaux: usize,
    couleur: [f32; 4],
) -> (Vec<Sommet>, Vec<u16>) {
    let mut sommets = Vec::with_capacity((segments + 1) * (anneaux + 1));
    let mut indices = Vec::with_capacity(segments * anneaux * 6);
    for anneau in 0..=anneaux {
        let phi = PI * 0.5 * anneau as f32 / anneaux as f32;
        for segment in 0..segments {
            let theta = TAU * segment as f32 / segments as f32;
            let position = point_dome(rayon, phi, theta);
            sommets.push(Sommet::nouveau(
                position,
                position.normalize(),
                couleur,
                [
                    segment as f32 / segments as f32,
                    anneau as f32 / anneaux as f32,
                ],
            ));
        }
    }
    for anneau in 0..anneaux {
        for segment in 0..segments {
            let suivant = (segment + 1) % segments;
            let a = (anneau * segments + segment) as u16;
            let b = (anneau * segments + suivant) as u16;
            let c = ((anneau + 1) * segments + segment) as u16;
            let d = ((anneau + 1) * segments + suivant) as u16;
            indices.extend([a, b, c, b, d, c]);
        }
    }
    (sommets, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_rotor_avance_avec_le_temps() {
        assert_eq!(angle_rotor(0.0), 0.0);
        assert!(angle_rotor(1.0) > angle_rotor(0.5));
    }

    #[test]
    fn la_bulle_a_des_normales_et_des_indices() {
        let (sommets, indices) = geometrie_dome(1.0, 8, 4, [1.0; 4]);
        assert!(!sommets.is_empty());
        assert!(!indices.is_empty());
        assert!(sommets.iter().all(|sommet| sommet.normale != [0.0; 3]));
        assert!(sommets.iter().all(|sommet| sommet.position[1] >= -0.0001));
    }
}

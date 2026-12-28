use std::f32::consts::{PI, TAU};

use engine::graphique::Sommet;
use glam::{EulerRot, Mat4, Quat, Vec3};

use super::schema::{
    CubeMenu, DisqueMenu, DomeMenu, MenuDonnees, PlanMenu, PyramideMenu, RotorMenu, ToitMenu,
};
use crate::scene::geometrie::{geometrie_cube, geometrie_plan};

#[derive(Default)]
pub(super) struct GeometrieMenu {
    pub(super) sommets: Vec<Sommet>,
    pub(super) indices: Vec<u16>,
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

    fn fusionner(&mut self, autre: GeometrieMenu) {
        let base = self.sommets.len() as u16;
        self.sommets.extend(autre.sommets);
        self.indices
            .extend(autre.indices.into_iter().map(|index| index + base));
    }

    fn plan(&mut self, donnees: &PlanMenu) {
        let (sommets, indices) = geometrie_plan(
            donnees.dimensions[0],
            donnees.dimensions[1],
            donnees.couleur,
        );
        self.ajouter(
            sommets,
            indices,
            Mat4::from_translation(donnees.centre.into()),
        );
    }

    fn disque(&mut self, donnees: &DisqueMenu) {
        let (sommets, indices) = geometrie_disque(donnees.rayon, donnees.segments, donnees.couleur);
        self.ajouter(
            sommets,
            indices,
            Mat4::from_translation(donnees.centre.into()),
        );
    }

    fn cube(&mut self, donnees: &CubeMenu) {
        let (sommets, indices) = geometrie_cube(donnees.dimensions.into(), donnees.couleur);
        self.ajouter(
            sommets,
            indices,
            transformation(donnees.centre, donnees.rotation_degres),
        );
    }

    fn pale(&mut self, donnees: &CubeMenu) {
        let (sommets, indices) = geometrie_cube(donnees.dimensions.into(), donnees.couleur);
        self.ajouter(
            sommets,
            indices,
            rotation(donnees.rotation_degres) * Mat4::from_translation(donnees.centre.into()),
        );
    }

    fn toit(&mut self, donnees: &ToitMenu) {
        let (sommets, indices) = geometrie_toit(
            donnees.dimensions[0],
            donnees.dimensions[1],
            donnees.dimensions[2],
            donnees.couleur,
        );
        self.ajouter(
            sommets,
            indices,
            transformation(donnees.centre, donnees.rotation_degres),
        );
    }

    fn pyramide(&mut self, donnees: &PyramideMenu) {
        let (sommets, indices) = geometrie_pyramide(
            donnees.dimensions[0],
            donnees.dimensions[1],
            donnees.dimensions[2],
            donnees.couleur,
        );
        self.ajouter(
            sommets,
            indices,
            transformation(donnees.centre, donnees.rotation_degres),
        );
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

fn transformation(centre: [f32; 3], rotation_degres: [f32; 3]) -> Mat4 {
    Mat4::from_translation(centre.into()) * rotation(rotation_degres)
}

fn rotation(rotation_degres: [f32; 3]) -> Mat4 {
    Mat4::from_euler(
        EulerRot::XYZ,
        rotation_degres[0].to_radians(),
        rotation_degres[1].to_radians(),
        rotation_degres[2].to_radians(),
    )
}

pub(super) fn construire_statique(donnees: &MenuDonnees) -> GeometrieMenu {
    let mut statique = GeometrieMenu::default();
    for plan in &donnees.plans {
        statique.plan(plan);
    }
    for disque in &donnees.disques {
        statique.disque(disque);
    }
    for cube in &donnees.cubes {
        statique.cube(cube);
    }
    for toit in &donnees.toits {
        statique.toit(toit);
    }
    for pyramide in &donnees.pyramides {
        statique.pyramide(pyramide);
    }
    statique.fusionner(geometrie_armatures(&donnees.dome));
    statique
}

pub(super) fn construire_rotor(donnees: &RotorMenu) -> GeometrieMenu {
    let mut rotor = GeometrieMenu::default();
    for pale in &donnees.pales {
        rotor.pale(pale);
    }
    rotor.cube(&donnees.moyeu);
    rotor
}

pub(super) fn construire_dome(donnees: &DomeMenu) -> GeometrieMenu {
    let mut dome = GeometrieMenu::default();
    let (sommets, indices) = geometrie_dome(
        donnees.rayon,
        donnees.segments,
        donnees.anneaux,
        donnees.couleur,
    );
    dome.ajouter(sommets, indices, Mat4::IDENTITY);
    dome
}

fn geometrie_armatures(donnees: &DomeMenu) -> GeometrieMenu {
    let mut armatures = GeometrieMenu::default();
    for longitude in 0..donnees.longitudes {
        let theta = TAU * longitude as f32 / donnees.longitudes as f32;
        for segment in 0..donnees.anneaux {
            let phi_debut = PI * 0.5 * segment as f32 / donnees.anneaux as f32;
            let phi_fin = PI * 0.5 * (segment + 1) as f32 / donnees.anneaux as f32;
            armatures.barre(
                point_dome_monde(donnees, phi_debut, theta),
                point_dome_monde(donnees, phi_fin, theta),
                donnees.epaisseur_armature,
                donnees.couleur_armature,
            );
        }
    }
    for &anneau in &donnees.anneaux_armatures {
        let phi = PI * 0.5 * anneau as f32 / donnees.anneaux as f32;
        for segment in 0..donnees.segments {
            let theta_debut = TAU * segment as f32 / donnees.segments as f32;
            let theta_fin = TAU * (segment + 1) as f32 / donnees.segments as f32;
            armatures.barre(
                point_dome_monde(donnees, phi, theta_debut),
                point_dome_monde(donnees, phi, theta_fin),
                donnees.epaisseur_armature,
                donnees.couleur_armature,
            );
        }
    }
    armatures
}

fn point_dome_monde(donnees: &DomeMenu, phi: f32, theta: f32) -> Vec3 {
    Vec3::from(donnees.centre) + point_dome(donnees.rayon, phi, theta)
}

fn point_dome(rayon: f32, phi: f32, theta: f32) -> Vec3 {
    Vec3::new(
        rayon * phi.sin() * theta.cos(),
        rayon * phi.cos(),
        rayon * phi.sin() * theta.sin(),
    )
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
    fn les_pales_sont_reparties_autour_du_moyeu() {
        let palette = crate::palette::Palette::analyser(crate::palette::Palette::embarquee())
            .expect("palette embarquée");
        let donnees = MenuDonnees::analyser(MenuDonnees::embarquee(), &palette)
            .expect("données du menu embarquées");
        let rotor = construire_rotor(&donnees.rotor);
        assert!(rotor
            .sommets
            .iter()
            .any(|sommet| sommet.position[0].abs() > 0.5));
    }

    #[test]
    fn le_dome_est_une_demi_sphere() {
        let (sommets, indices) = geometrie_dome(1.0, 8, 4, [1.0; 4]);
        assert!(!sommets.is_empty());
        assert!(!indices.is_empty());
        assert!(sommets.iter().all(|sommet| sommet.normale != [0.0; 3]));
        assert!(sommets.iter().all(|sommet| sommet.position[1] >= -0.0001));
    }
}

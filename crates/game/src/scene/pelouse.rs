//! Disposition et déformation procédurale des zones de pelouse.

use glam::{Mat4, Quat, Vec3};

use crate::simulation::schema::{PelouseScene, VentScene};

use super::vent;

const VITESSE_DE_FORMATION: f32 = 10.0;
const VITESSE_RETOUR: f32 = 4.0;
const INCLINAISON_MAX: f32 = 0.8;

#[derive(Clone, Copy)]
pub(crate) struct EtatTouffe {
    deformation: f32,
    direction: Vec3,
}

impl EtatTouffe {
    pub(crate) fn nouvelle() -> Self {
        Self {
            deformation: 0.0,
            direction: Vec3::X,
        }
    }

    pub(crate) fn mettre_a_jour(
        &mut self,
        position_touffe: Vec3,
        position_joueur: Vec3,
        zone_active: bool,
        rayon: f32,
        dt: f32,
    ) {
        let ecart = position_touffe - position_joueur;
        let ecart_horizontal = Vec3::new(ecart.x, 0.0, ecart.z);
        let distance = ecart_horizontal.length();
        let cible = if zone_active {
            (1.0 - distance / rayon.max(0.0001)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if cible > 0.0 {
            self.direction = if distance > 0.0001 {
                ecart_horizontal / distance
            } else {
                Vec3::X
            };
        }

        let dt = dt.max(0.0);
        let vitesse = if cible > self.deformation {
            VITESSE_DE_FORMATION
        } else {
            VITESSE_RETOUR
        };
        let variation = cible - self.deformation;
        self.deformation += variation.clamp(-vitesse * dt, vitesse * dt);
    }
}

pub(crate) fn positions(pelouse: &PelouseScene) -> Vec<Vec3> {
    positions_dans_zone(pelouse.centre, pelouse.dimensions, pelouse.nombre_touffes)
}

pub(crate) fn positions_dans_zone(
    centre: Vec3,
    dimensions: Vec3,
    nombre_touffes: usize,
) -> Vec<Vec3> {
    let colonnes = (nombre_touffes as f32).sqrt().ceil() as usize;
    let colonnes = colonnes.max(1);
    let lignes = nombre_touffes.div_ceil(colonnes);
    (0..nombre_touffes)
        .map(|index| {
            let colonne = index % colonnes;
            let rangee = index / colonnes;
            let x = ((colonne as f32 + 0.5) / colonnes as f32 - 0.5) * dimensions.x * 0.8;
            let z = ((rangee as f32 + 0.5) / lignes as f32 - 0.5) * dimensions.z * 0.8;
            centre + Vec3::new(x, 0.0, z)
        })
        .collect()
}

pub(crate) fn rotation_pour_index(index: usize) -> f32 {
    index as f32 * 0.7
}

pub(crate) fn phase_pour_index(index: usize) -> f32 {
    index as f32 * 0.9
}

pub(crate) fn transformation(
    position: Vec3,
    rotation_y: f32,
    temps: f32,
    phase: f32,
    vent: VentScene,
    etat: &EtatTouffe,
) -> Mat4 {
    let angle_vent = vent::angle(temps, phase, vent);
    let inclinaison =
        Vec3::Y + etat.direction * (etat.deformation * INCLINAISON_MAX) + Vec3::X * angle_vent;
    let rotation = Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, inclinaison.normalize()));
    Mat4::from_translation(position) * rotation * Mat4::from_rotation_y(rotation_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;
    use std::hint::black_box;
    use std::time::Instant;

    fn zone_de_test() -> PelouseScene {
        PelouseScene {
            centre: Vec3::new(1.0, 0.0, 2.0),
            dimensions: Vec3::new(4.0, 0.4, 6.0),
            taille_touffe: Vec3::new(0.28, 0.38, 0.28),
            nombre_touffes: 12,
            couleur: [0.2, 0.6, 0.2, 1.0],
            rayon_deformation: 1.0,
        }
    }

    #[test]
    fn les_touffes_restent_dans_leur_zone() {
        let zone = zone_de_test();
        let positions = positions(&zone);
        assert_eq!(positions.len(), zone.nombre_touffes);
        assert!(positions.iter().all(|position| {
            (position.x - zone.centre.x).abs() <= zone.dimensions.x * 0.4 + 1e-6
                && (position.z - zone.centre.z).abs() <= zone.dimensions.z * 0.4 + 1e-6
        }));
    }

    #[test]
    fn la_deformation_suit_le_joueur_puis_revient() {
        let mut etat = EtatTouffe::nouvelle();
        etat.mettre_a_jour(Vec3::ZERO, Vec3::new(0.5, 0.6, 0.0), true, 1.0, 0.1);
        assert!(etat.deformation > 0.0);
        assert!(etat.direction.x < 0.0);
        let deformation = etat.deformation;

        etat.mettre_a_jour(Vec3::ZERO, Vec3::new(0.5, 0.6, 0.0), false, 1.0, 0.1);
        assert!(etat.deformation < deformation);
    }

    #[test]
    fn la_transformation_garde_la_base_a_sa_position() {
        let vent = VentScene {
            vitesse: 1.0,
            amplitude: 0.1,
        };
        let etat = EtatTouffe {
            deformation: 0.5,
            direction: Vec3::X,
        };
        let position = Vec3::new(2.0, 0.0, -1.0);
        let monde = transformation(position, 0.4, FRAC_PI_2, 0.0, vent, &etat);
        assert!((monde.transform_point3(Vec3::ZERO) - position).length() < 1e-6);
    }

    #[test]
    #[ignore = "benchmark manuel CPU"]
    fn bench_transformation_cpu() {
        const FRAMES: usize = 1200;

        let palette = crate::palette::Palette::analyser(crate::palette::Palette::embarquee())
            .expect("palette embarquée");
        let scene = crate::simulation::schema::SceneDonnees::analyser(
            crate::simulation::schema::SceneDonnees::prairie_embarquee(),
            &palette,
        )
        .expect("prairie embarquée");
        let facteur = std::env::var("LEJEUX_BENCH_FACTEUR")
            .ok()
            .and_then(|valeur| valeur.parse::<f32>().ok())
            .unwrap_or(1.0);
        assert!(facteur > 0.0, "le facteur de densité doit être positif");

        let mut touffes = Vec::new();
        for zone in &scene.pelouses {
            let nombre = (zone.nombre_touffes as f32 * facteur).ceil() as usize;
            for (index, position) in positions_dans_zone(zone.centre, zone.dimensions, nombre)
                .into_iter()
                .enumerate()
            {
                touffes.push((
                    position,
                    EtatTouffe::nouvelle(),
                    zone.rayon_deformation,
                    rotation_pour_index(index),
                    phase_pour_index(index),
                ));
            }
        }

        let position_joueur = Vec3::new(0.0, 0.6, 0.0);
        let mut empreinte = 0.0;
        let debut = Instant::now();
        for frame in 0..FRAMES {
            let temps = frame as f32 / 60.0;
            for (position, etat, rayon, rotation, phase) in &mut touffes {
                etat.mettre_a_jour(*position, position_joueur, true, *rayon, 1.0 / 60.0);
                let monde = transformation(*position, *rotation, temps, *phase, scene.vent, etat);
                empreinte += monde.w_axis.x;
            }
        }
        let duree = debut.elapsed();
        let _ = black_box(empreinte);
        let ms_par_frame = duree.as_secs_f64() * 1000.0 / FRAMES as f64;
        println!(
            "benchmark CPU: facteur={facteur}, touffes={}, frames={FRAMES}, {ms_par_frame:.3} ms/frame",
            touffes.len()
        );
    }
}

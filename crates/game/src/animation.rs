//! Animation procédurale en pièces rigides, sans skinning.

use glam::Vec3;
use std::f32::consts::TAU;

const VITESSE_MIN_MARCHE: f32 = 0.05;
const AMPLITUDE_JAMBES: f32 = 0.55;
const AMPLITUDE_BRAS: f32 = 0.35;
const AMPLITUDE_IDLE: f32 = 0.025;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnglesPieces {
    pub torse: f32,
    pub tete: f32,
    pub bras_gauche: f32,
    pub bras_droit: f32,
    pub jambe_gauche: f32,
    pub jambe_droit: f32,
}

pub struct AnimationPersonnage {
    phase_marche: f32,
    temps_idle: f32,
    orientation: f32,
    en_marche: bool,
}

impl AnimationPersonnage {
    pub fn nouvelle(orientation: f32) -> Self {
        Self {
            phase_marche: 0.0,
            temps_idle: 0.0,
            orientation,
            en_marche: false,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32, vitesse: Vec3, au_sol: bool) {
        let direction = Vec3::new(vitesse.x, 0.0, vitesse.z);
        let orientation = if direction.length() > VITESSE_MIN_MARCHE {
            direction.x.atan2(direction.z)
        } else {
            self.orientation
        };
        self.mettre_a_jour_avec_orientation(dt, vitesse, au_sol, orientation);
    }

    pub fn mettre_a_jour_avec_orientation(
        &mut self,
        dt: f32,
        vitesse: Vec3,
        au_sol: bool,
        orientation: f32,
    ) {
        self.orientation = orientation;
        let dt = dt.max(0.0);
        let direction = Vec3::new(vitesse.x, 0.0, vitesse.z);
        let vitesse_horizontale = direction.length();
        self.en_marche = au_sol && vitesse_horizontale > VITESSE_MIN_MARCHE;
        if self.en_marche {
            self.phase_marche =
                (self.phase_marche + dt * (4.0 + vitesse_horizontale * 3.0)).rem_euclid(TAU);
        } else {
            self.temps_idle += dt;
        }
    }

    pub fn angles(&self) -> AnglesPieces {
        if self.en_marche {
            let oscillation = self.phase_marche.sin();
            let balancement_torse = (self.phase_marche * 2.0).sin() * 0.025;
            AnglesPieces {
                torse: balancement_torse,
                tete: -balancement_torse * 0.5,
                bras_gauche: -oscillation * AMPLITUDE_BRAS,
                bras_droit: oscillation * AMPLITUDE_BRAS,
                jambe_gauche: oscillation * AMPLITUDE_JAMBES,
                jambe_droit: -oscillation * AMPLITUDE_JAMBES,
            }
        } else {
            let idle = (self.temps_idle * 2.0).sin() * AMPLITUDE_IDLE;
            AnglesPieces {
                torse: idle,
                tete: -idle * 0.5,
                bras_gauche: idle * 0.5,
                bras_droit: -idle * 0.5,
                jambe_gauche: 0.0,
                jambe_droit: 0.0,
            }
        }
    }

    pub fn orientation(&self) -> f32 {
        self.orientation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn au_repos_les_jambes_restent_neutres_et_le_torse_respire() {
        let mut animation = AnimationPersonnage::nouvelle(0.0);
        for _ in 0..60 {
            animation.mettre_a_jour(DT, Vec3::ZERO, true);
        }
        let angles = animation.angles();
        assert_eq!(angles.jambe_gauche, 0.0);
        assert_eq!(angles.jambe_droit, 0.0);
        assert!(angles.torse.abs() > 0.01);
    }

    #[test]
    fn la_marche_fait_osciller_les_membres_en_opposition() {
        let mut animation = AnimationPersonnage::nouvelle(0.0);
        animation.mettre_a_jour(DT, Vec3::new(0.0, 0.0, -3.0), true);
        let angles = animation.angles();
        assert!(angles.jambe_gauche.abs() > 0.1);
        assert!((angles.jambe_gauche + angles.jambe_droit).abs() < 1e-6);
        assert!((angles.bras_gauche + angles.bras_droit).abs() < 1e-6);
        assert!((animation.orientation() - PI).abs() < 1e-6);
    }

    #[test]
    fn arret_de_la_vitesse_revient_a_une_pose_neutre_des_jambes() {
        let mut animation = AnimationPersonnage::nouvelle(0.0);
        animation.mettre_a_jour(DT, Vec3::new(3.0, 0.0, 0.0), true);
        animation.mettre_a_jour(DT, Vec3::ZERO, true);
        let angles = animation.angles();
        assert_eq!(angles.jambe_gauche, 0.0);
        assert_eq!(angles.jambe_droit, 0.0);
    }

    #[test]
    fn l_orientation_explicite_fait_tourner_le_personnage_a_l_arret() {
        let mut animation = AnimationPersonnage::nouvelle(0.0);

        animation.mettre_a_jour_avec_orientation(DT, Vec3::ZERO, true, PI / 2.0);

        assert!((animation.orientation() - PI / 2.0).abs() < 1e-6);
    }
}

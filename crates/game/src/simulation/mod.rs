pub mod personnage;
pub mod schema;
#[cfg(test)]
mod tests;

use glam::Vec3;
use rapier3d::control::KinematicCharacterController;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

pub const GRAVITE: f32 = 20.0;
pub const PORTEE_REBELLE: f32 = 1.5;

#[derive(Default)]
pub struct Entrees {
    pub avancer: bool,
    pub reculer: bool,
    pub gauche: bool,
    pub droite: bool,
}

pub struct Monde {
    physique: MondePhysique,
    controleur: KinematicCharacterController,
    personnage: personnage::Personnage,
    mur_reference: schema::Boite,
    position_rebelle: Option<Vec3>,
    pub azimut_camera: f32,
}

impl Monde {
    pub fn nouveau(scene: &schema::SceneDonnees) -> Self {
        let mut physique = MondePhysique::new();

        schema::installer_scene(scene, &mut physique);
        let personnage = personnage::Personnage::nouveau(
            &mut physique,
            Vec3::new(0.0, personnage::DEMI_HAUTEUR, 0.0),
        );

        Self {
            physique,
            controleur: KinematicCharacterController::default(),
            personnage,
            mur_reference: scene.mur_reference,
            position_rebelle: scene.rebelle.as_ref().map(|r| r.position),
            azimut_camera: 0.0,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        self.personnage.deplacer(
            &mut self.physique,
            &self.controleur,
            entrees,
            self.azimut_camera,
            dt,
        );
        self.physique.step();
    }

    pub fn position_personnage(&self) -> Vec3 {
        self.personnage.position(&self.physique)
    }

    pub fn personnage_au_sol(&self) -> bool {
        self.personnage.au_sol()
    }

    pub fn teleporter_personnage(&mut self, position: Vec3) {
        self.personnage.teleporter(&mut self.physique, position);
    }

    pub fn distance_personnage_mur(&self) -> f32 {
        schema::distance_mur(self.position_personnage(), &self.mur_reference)
    }

    pub fn rebelle_a_portee(&self) -> bool {
        let Some(position_rebelle) = self.position_rebelle else {
            return false;
        };
        let ecart = self.position_personnage() - position_rebelle;
        ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_REBELLE * PORTEE_REBELLE
    }

    pub fn position_rebelle(&self) -> Option<Vec3> {
        self.position_rebelle
    }
}

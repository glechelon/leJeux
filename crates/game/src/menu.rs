mod geometrie;
mod schema;

pub use schema::MenuDonnees;

use engine::graphique::{Ambiance, Dispositions, Maillage};
use geometrie::GeometrieMenu;
use glam::Mat4;

pub struct Menu {
    statique: Maillage,
    rotor: Maillage,
    bulle: Maillage,
    ambiance: Ambiance,
    temps: f32,
    position_rotor: glam::Vec3,
    vitesse_rotor: f32,
    centre_dome: glam::Vec3,
    cible: glam::Vec3,
    distance_camera: f32,
}

impl Menu {
    pub fn nouveau(
        donnees: &MenuDonnees,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
    ) -> Self {
        let geometrie_statique = geometrie::construire_statique(donnees);
        let statique = creer_maillage(&geometrie_statique, device, queue, dispositions);
        let geometrie_rotor = geometrie::construire_rotor(&donnees.rotor);
        let rotor = creer_maillage(&geometrie_rotor, device, queue, dispositions);
        let geometrie_bulle = geometrie::construire_dome(&donnees.dome);
        let bulle = creer_maillage(&geometrie_bulle, device, queue, dispositions);
        bulle.definir_emission(queue, true);
        bulle.definir_contour(queue, false);

        Self {
            statique,
            rotor,
            bulle,
            ambiance: Ambiance {
                ambiant: donnees.ambiance.ambiant,
                direction_astre: donnees.ambiance.astre_direction,
                couleur_astre: donnees.ambiance.astre_couleur,
                ponctuelles: Vec::new(),
                jour: donnees.ambiance.jour,
            },
            temps: 0.0,
            position_rotor: donnees.rotor.position.into(),
            vitesse_rotor: donnees.rotor.vitesse,
            centre_dome: donnees.dome.centre.into(),
            cible: donnees.camera.cible.into(),
            distance_camera: donnees.camera.distance,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32) {
        self.temps += dt.max(0.0);
    }

    pub fn cible(&self) -> glam::Vec3 {
        self.cible
    }

    pub fn distance_camera(&self) -> f32 {
        self.distance_camera
    }

    pub fn ambiance(&self) -> &Ambiance {
        &self.ambiance
    }

    pub fn maillages(&self) -> Vec<(&Maillage, Mat4)> {
        vec![
            (&self.statique, Mat4::IDENTITY),
            (
                &self.rotor,
                Mat4::from_translation(self.position_rotor)
                    * Mat4::from_rotation_z(angle_rotor(self.temps, self.vitesse_rotor)),
            ),
            (&self.bulle, Mat4::from_translation(self.centre_dome)),
        ]
    }
}

fn creer_maillage(
    geometrie: &GeometrieMenu,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &Dispositions,
) -> Maillage {
    Maillage::nouveau(
        device,
        queue,
        dispositions,
        &geometrie.sommets,
        &geometrie.indices,
        None,
    )
}

fn angle_rotor(temps: f32, vitesse: f32) -> f32 {
    temps * vitesse
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_rotor_avance_avec_le_temps() {
        assert_eq!(angle_rotor(0.0, 1.3), 0.0);
        assert!(angle_rotor(1.0, 1.3) > angle_rotor(0.5, 1.3));
    }
}

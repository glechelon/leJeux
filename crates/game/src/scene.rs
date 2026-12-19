//! Scène visuelle : dérive ses maillages des données de simulation.

mod geometrie;

use anyhow::Context;
use glam::{Mat4, Vec3};

use crate::simulation::schema::SceneDonnees;
use crate::simulation::DEMI_HAUTEUR_PERSONNAGE;
use engine::graphique::{
    charger_image, chemin_asset, Ambiance, Dispositions, LumierePonctuelle, Maillage, ModeleGltf,
};

pub struct Scene {
    pub joueur: ModeleGltf,
    sol: Maillage,
    boites: Vec<(Maillage, Vec3)>,
    devantures: Vec<(Maillage, Mat4)>,
    modeles: Vec<(ModeleGltf, Vec3, f32)>,
    interlocuteurs: Vec<(ModeleGltf, Mat4)>,
    ambiance: Ambiance,
}

impl Scene {
    pub fn construire(
        scene: &SceneDonnees,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
    ) -> anyhow::Result<Self> {
        let joueur = ModeleGltf::charger(
            &chemin_asset(&scene.joueur_modele),
            device,
            queue,
            dispositions,
        )?;

        let (sommets_sol, indices_sol) = geometrie::geometrie_plan(
            scene.sol.demi_dimensions.x * 2.0,
            scene.sol.demi_dimensions.z * 2.0,
            scene.sol.couleur,
        );
        let image_sol = scene
            .sol
            .texture
            .as_deref()
            .map(|texture| charger_image(&chemin_asset(texture)))
            .transpose()?;
        let sol = Maillage::nouveau(
            device,
            queue,
            dispositions,
            &sommets_sol,
            &indices_sol,
            image_sol.as_ref(),
        );
        sol.definir_contour(queue, false);

        let mut boites = Vec::new();
        for boite in scene.boites_visuelles() {
            let (sommets, indices) =
                geometrie::geometrie_cube(boite.demi_dimensions * 2.0, boite.couleur);
            let image = boite
                .texture
                .as_deref()
                .map(|texture| charger_image(&chemin_asset(texture)))
                .transpose()?;
            let maillage = Maillage::nouveau(
                device,
                queue,
                dispositions,
                &sommets,
                &indices,
                image.as_ref(),
            );
            boites.push((maillage, boite.centre));
        }

        let mut devantures = Vec::new();
        let mut ponctuelles = Vec::new();
        for devanture in &scene.devantures {
            let orientation = Mat4::from_rotation_y(devanture.rotation_y);
            let monde = Mat4::from_translation(devanture.centre) * orientation;
            let image = charger_image(&chemin_asset(&devanture.texture))?;
            let couleur = [
                devanture.couleur[0],
                devanture.couleur[1],
                devanture.couleur[2],
                1.0,
            ];
            let (sommets, indices) =
                geometrie::geometrie_quad_facade(devanture.largeur, devanture.hauteur, couleur);
            let maillage = Maillage::nouveau(
                device,
                queue,
                dispositions,
                &sommets,
                &indices,
                Some(&image),
            );
            maillage.definir_emission(queue, devanture.emissif);
            maillage.definir_contour(queue, false);
            devantures.push((maillage, monde));
            if let Some(lumiere) = &devanture.lumiere {
                let avant = orientation.transform_point3(Vec3::Z);
                ponctuelles.push(LumierePonctuelle {
                    position: (devanture.centre + avant * 0.7 + Vec3::Y * 0.2).to_array(),
                    rayon: lumiere.portee,
                    couleur: devanture.couleur,
                    intensite: lumiere.intensite,
                });
            }
        }

        let ambiance = Ambiance {
            ambiant: scene.ambiance.ambiant.to_array(),
            direction_lune: scene.ambiance.lune_direction.to_array(),
            couleur_lune: scene.ambiance.lune_couleur.to_array(),
            ponctuelles,
        };

        let mut modeles = Vec::new();
        for modele in &scene.modeles {
            let chemin = chemin_asset(&modele.chemin);
            let gltf = ModeleGltf::charger(&chemin, device, queue, dispositions)
                .with_context(|| format!("chargement du modèle {}", modele.chemin))?;
            modeles.push((gltf, modele.position, modele.rotation_y));
        }

        let interlocuteurs = scene
            .interlocuteurs
            .iter()
            .filter_map(|i| i.modele.as_ref().map(|chemin| (i, chemin)))
            .map(|(i, chemin)| {
                ModeleGltf::charger(&chemin_asset(chemin), device, queue, dispositions).map(
                    |modele| {
                        let monde = Mat4::from_translation(i.position)
                            * Mat4::from_rotation_y(i.rotation_y);
                        (modele, monde)
                    },
                )
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(Self {
            joueur,
            sol,
            boites,
            devantures,
            modeles,
            interlocuteurs,
            ambiance,
        })
    }

    pub fn ambiance(&self) -> &Ambiance {
        &self.ambiance
    }

    pub fn maillages(&self, position_joueur: Vec3) -> Vec<(&Maillage, Mat4)> {
        let monde_joueur =
            Mat4::from_translation(position_joueur - Vec3::Y * DEMI_HAUTEUR_PERSONNAGE);
        let mut rendus = vec![(&self.sol, Mat4::IDENTITY)];
        for (maillage, centre) in &self.boites {
            rendus.push((maillage, Mat4::from_translation(*centre)));
        }
        for (maillage, monde) in &self.devantures {
            rendus.push((maillage, *monde));
        }
        for (modele, position, rotation_y) in &self.modeles {
            let monde = Mat4::from_translation(*position) * Mat4::from_rotation_y(*rotation_y);
            for (maillage, locale) in modele.sous_maillages() {
                rendus.push((maillage, monde * *locale));
            }
        }
        for (modele, monde) in &self.interlocuteurs {
            for (maillage, locale) in modele.sous_maillages() {
                rendus.push((maillage, monde * *locale));
            }
        }
        for (maillage, locale) in self.joueur.sous_maillages() {
            rendus.push((maillage, monde_joueur * *locale));
        }
        rendus
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_quad_facade_a_ses_uv_et_dimensions() {
        let (sommets, indices) = geometrie::geometrie_quad_facade(2.0, 4.0, [1.0; 4]);
        assert_eq!(sommets.len(), 4);
        assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
        // v=0 en haut : les sommets hauts portent v=0 (enseigne en haut)
        assert_eq!(sommets[2].uv, [1.0, 0.0]);
        assert_eq!(sommets[3].uv, [0.0, 0.0]);
        assert_eq!(sommets[0].uv, [0.0, 1.0]);
        assert_eq!(sommets[2].position, [1.0, 2.0, 0.0]);
    }
}

mod geometrie;

use anyhow::Context;
use glam::{Mat4, Vec3};

use crate::simulation::schema::SceneDonnees;
use engine::graphique::{chemin_asset, Maillage, ModeleGltf};

use crate::simulation::personnage::DEMI_HAUTEUR;

const COTE_PERSONNAGE: f32 = 0.6;

pub struct Scene {
    pub personnage: Maillage,
    sol: Maillage,
    boites: Vec<(Maillage, Vec3)>,
    modeles: Vec<(ModeleGltf, Vec3, f32)>,
}

impl Scene {
    pub fn construire(
        scene: &SceneDonnees,
        device: &wgpu::Device,
        disposition_modele: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Self> {
        let (sommets_personnage, indices_personnage) =
            geometrie::geometrie_cube(Vec3::splat(COTE_PERSONNAGE), [0.92, 0.45, 0.20, 1.0]);
        let personnage = Maillage::nouveau(
            device,
            disposition_modele,
            &sommets_personnage,
            &indices_personnage,
        );

        let (sommets_sol, indices_sol) = geometrie::geometrie_plan(
            scene.sol.demi_dimensions.x * 2.0,
            scene.sol.demi_dimensions.z * 2.0,
            scene.sol.couleur,
        );
        let sol = Maillage::nouveau(device, disposition_modele, &sommets_sol, &indices_sol);

        let mut boites = Vec::new();
        for boite in scene.toutes_les_boites_solides() {
            let (sommets, indices) =
                geometrie::geometrie_cube(boite.demi_dimensions * 2.0, boite.couleur);
            let maillage = Maillage::nouveau(device, disposition_modele, &sommets, &indices);
            boites.push((maillage, boite.centre));
        }

        let mut modeles = Vec::new();
        for modele in &scene.modeles {
            let chemin = chemin_asset(&modele.chemin);
            let gltf = ModeleGltf::charger(&chemin, device, disposition_modele)
                .with_context(|| format!("chargement du modèle {}", modele.chemin))?;
            modeles.push((gltf, modele.position, modele.rotation_y));
        }

        Ok(Self {
            personnage,
            sol,
            boites,
            modeles,
        })
    }

    pub fn maillages(&self, position_personnage: Vec3) -> Vec<(&Maillage, Mat4)> {
        let position_visuelle =
            position_personnage - Vec3::Y * (DEMI_HAUTEUR - COTE_PERSONNAGE / 2.0);
        let modele_personnage = Mat4::from_translation(position_visuelle);
        let mut rendus = vec![(&self.sol, Mat4::IDENTITY)];
        for (maillage, centre) in &self.boites {
            rendus.push((maillage, Mat4::from_translation(*centre)));
        }
        for (modele, position, rotation_y) in &self.modeles {
            let monde = Mat4::from_translation(*position) * Mat4::from_rotation_y(*rotation_y);
            for (maillage, locale) in modele.sous_maillages() {
                rendus.push((maillage, monde * *locale));
            }
        }
        rendus.push((&self.personnage, modele_personnage));
        rendus
    }
}

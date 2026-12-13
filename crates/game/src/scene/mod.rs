mod geometrie;

use anyhow::Context;
use glam::{Mat4, Vec3};

use engine::graphique::{chemin_asset, Maillage, ModeleGltf};

const COTE_PERSONNAGE: f32 = 0.6;
const POSITION_CUBE_GLT: Vec3 = Vec3::new(2.5, 0.5, -3.0);

pub struct Scene {
    pub personnage: Maillage,
    pub sol: Maillage,
    pub obstacles: Vec<Maillage>,
    positions_obstacles: Vec<Vec3>,
    cube_gltf: ModeleGltf,
}

impl Scene {
    pub fn construire(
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

        let (sommets_sol, indices_sol) =
            geometrie::geometrie_plan(16.0, 16.0, [0.55, 0.58, 0.50, 1.0]);
        let sol = Maillage::nouveau(device, disposition_modele, &sommets_sol, &indices_sol);

        let mut obstacles = Vec::new();
        let mut positions_obstacles = Vec::new();
        for boite in crate::simulation::schema::OBSTACLES {
            let (sommets, indices) =
                geometrie::geometrie_cube(boite.demi_dimensions * 2.0, [0.42, 0.38, 0.34, 1.0]);
            obstacles.push(Maillage::nouveau(
                device,
                disposition_modele,
                &sommets,
                &indices,
            ));
            positions_obstacles.push(boite.centre);
        }

        let cube_gltf =
            ModeleGltf::charger(&chemin_asset("cube_test.gltf"), device, disposition_modele)
                .context("chargement du cube glTF de test")?;

        Ok(Self {
            personnage,
            sol,
            obstacles,
            positions_obstacles,
            cube_gltf,
        })
    }

    pub fn maillages(&self, position_personnage: Vec3) -> Vec<(&Maillage, glam::Mat4)> {
        let position_visuelle = position_personnage
            - Vec3::Y * (crate::simulation::personnage::DEMI_HAUTEUR - COTE_PERSONNAGE / 2.0);
        let modele_personnage = glam::Mat4::from_translation(position_visuelle);
        let mut rendus = vec![(&self.sol, glam::Mat4::IDENTITY)];
        for (obstacle, position) in self.obstacles.iter().zip(&self.positions_obstacles) {
            rendus.push((obstacle, glam::Mat4::from_translation(*position)));
        }
        for (maillage, locale) in self.cube_gltf.sous_maillages() {
            let monde = Mat4::from_translation(POSITION_CUBE_GLT) * *locale;
            rendus.push((maillage, monde));
        }
        rendus.push((&self.personnage, modele_personnage));
        rendus
    }
}

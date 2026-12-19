//! Scène visuelle : dérive ses maillages des données de simulation.

mod geometrie;

use anyhow::Context;
use glam::{Mat4, Vec3};

use crate::simulation::joueur::DEMI_HAUTEUR;
use crate::simulation::schema::{InterlocuteurScene, SceneDonnees};
use engine::graphique::{chemin_asset, Dispositions, Maillage, ModeleGltf};

const COULEUR_REBELLE: [f32; 4] = [0.72, 0.22, 0.18, 1.0];

pub struct Scene {
    pub joueur: ModeleGltf,
    sol: Maillage,
    boites: Vec<(Maillage, Vec3)>,
    modeles: Vec<(ModeleGltf, Vec3, f32)>,
    rebelle: Option<CorpsRebelle>,
    pnjs: Vec<(ModeleGltf, Mat4)>,
}

struct CorpsRebelle {
    maillages: Vec<(Maillage, Mat4)>,
    monde: Mat4,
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
        let sol = Maillage::nouveau(
            device,
            queue,
            dispositions,
            &sommets_sol,
            &indices_sol,
            None,
        );

        let mut boites = Vec::new();
        for boite in scene.toutes_les_boites_solides() {
            let (sommets, indices) =
                geometrie::geometrie_cube(boite.demi_dimensions * 2.0, boite.couleur);
            let maillage = Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
            boites.push((maillage, boite.centre));
        }

        let mut modeles = Vec::new();
        for modele in &scene.modeles {
            let chemin = chemin_asset(&modele.chemin);
            let gltf = ModeleGltf::charger(&chemin, device, queue, dispositions)
                .with_context(|| format!("chargement du modèle {}", modele.chemin))?;
            modeles.push((gltf, modele.position, modele.rotation_y));
        }

        let rebelle = scene
            .interlocuteurs
            .iter()
            .find(|i| i.nom == "Rebelle")
            .map(|rebelle| construire_rebelle(rebelle, device, queue, dispositions));

        let pnjs = scene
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
            modeles,
            rebelle,
            pnjs,
        })
    }

    pub fn maillages(&self, position_joueur: Vec3) -> Vec<(&Maillage, Mat4)> {
        let monde_joueur = Mat4::from_translation(position_joueur - Vec3::Y * DEMI_HAUTEUR);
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
        if let Some(corps) = &self.rebelle {
            for (maillage, locale) in &corps.maillages {
                rendus.push((maillage, corps.monde * *locale));
            }
        }
        for (modele, monde) in &self.pnjs {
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

fn construire_rebelle(
    rebelle: &InterlocuteurScene,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &Dispositions,
) -> CorpsRebelle {
    let (sommets_torse, indices_torse) =
        geometrie::geometrie_cube(Vec3::new(0.5, 0.8, 0.35), COULEUR_REBELLE);
    let torse = Maillage::nouveau(
        device,
        queue,
        dispositions,
        &sommets_torse,
        &indices_torse,
        None,
    );

    let (sommets_tete, indices_tete) = geometrie::geometrie_cube(Vec3::splat(0.3), COULEUR_REBELLE);
    let tete = Maillage::nouveau(
        device,
        queue,
        dispositions,
        &sommets_tete,
        &indices_tete,
        None,
    );

    CorpsRebelle {
        maillages: vec![
            (torse, Mat4::from_translation(Vec3::Y * 0.4)),
            (tete, Mat4::from_translation(Vec3::Y * 0.95)),
        ],
        monde: Mat4::from_translation(rebelle.position) * Mat4::from_rotation_y(rebelle.rotation_y),
    }
}

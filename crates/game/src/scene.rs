//! Scène visuelle : dérive ses maillages des données de simulation.

pub(crate) mod geometrie;
pub(crate) mod pelouse;
pub(crate) mod transformation;
pub(crate) mod vent;

use std::collections::HashSet;

use anyhow::Context;
use glam::{Mat4, Vec3};

use crate::animation::{AnglesPieces, AnimationPersonnage};
use crate::simulation::interlocuteurs::{GestionnaireInterlocuteurs, IndicateurQuete};
use crate::simulation::quete::ObjectifQuete;
use crate::simulation::schema::{SceneDonnees, VentScene};
use crate::simulation::{ScanPoursuite, DEMI_HAUTEUR_PERSONNAGE, ORIENTATION_INITIALE_JOUEUR};
use engine::graphique::{
    charger_image, chemin_asset, Ambiance, Dispositions, LumierePonctuelle, Maillage, ModeleGltf,
    RotationsLocales, Sommet,
};

struct IndicateurQueteVisuel {
    quete: String,
    interlocuteur: usize,
    maillage: Maillage,
    decalage: Vec3,
}

type GeometrieIndicateur = fn(f32, [f32; 4]) -> (Vec<Sommet>, Vec<u16>);

struct IndicateursVisuels {
    fleche: Maillage,
    coche: Maillage,
    decalage_fleche: Vec3,
    decalage_fleche_objet: Vec3,
    decalage_coche: Vec3,
}

struct TouffeVisuelle {
    maillage: Maillage,
    position: Vec3,
    rotation_y: f32,
    phase: f32,
    zone: usize,
    rayon_deformation: f32,
    etat: pelouse::EtatTouffe,
}

struct ObjetVisuel {
    maillage: Maillage,
    position: Vec3,
    indicateur: Option<Maillage>,
}

struct ParticuleVisuelle {
    maillage: Maillage,
    position: Vec3,
    phase: f32,
}

struct TraceVisuelle {
    id: String,
    position: Vec3,
    particules: Vec<ParticuleVisuelle>,
    anneau: Maillage,
}

const TAILLE_PARTICULE: f32 = 0.06;
const SEGMENTS_ANNEAU: usize = 48;

pub struct Scene {
    pub joueur: ModeleGltf,
    sol: Maillage,
    boites: Vec<(Maillage, Vec3)>,
    objets_quete: Vec<ObjetVisuel>,
    objets_ramasses: Vec<bool>,
    traces_poursuite: Vec<TraceVisuelle>,
    traces_visibles: Vec<bool>,
    scan: Option<ScanPoursuite>,
    touffes: Vec<TouffeVisuelle>,
    vent: VentScene,
    temps_vent: f32,
    devantures: Vec<(Maillage, Mat4)>,
    modeles: Vec<(ModeleGltf, Vec3, f32)>,
    interlocuteurs: Vec<(ModeleGltf, Mat4)>,
    indicateurs_quete: Vec<IndicateurQueteVisuel>,
    indicateurs_visuels: Option<IndicateursVisuels>,
    objectifs_quietes: Vec<ObjectifQuete>,
    temps_indicateurs: f32,
    ambiance: Ambiance,
    animation_joueur: AnimationPersonnage,
    animations_interlocuteurs: Vec<AnimationPersonnage>,
}

impl Scene {
    pub fn construire(
        scene: &SceneDonnees,
        interlocuteurs: &GestionnaireInterlocuteurs,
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

        let mut touffes = Vec::new();
        for (index_zone, zone) in scene.pelouses.iter().enumerate() {
            for (index, position) in pelouse::positions(zone).into_iter().enumerate() {
                let (sommets, indices) =
                    geometrie::geometrie_touffe(zone.taille_touffe, zone.couleur);
                let maillage =
                    Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
                maillage.definir_contour(queue, false);
                maillage.definir_deux_faces(queue, true);
                touffes.push(TouffeVisuelle {
                    maillage,
                    position,
                    rotation_y: pelouse::rotation_pour_index(index),
                    phase: pelouse::phase_pour_index(index),
                    zone: index_zone,
                    rayon_deformation: zone.rayon_deformation,
                    etat: pelouse::EtatTouffe::nouvelle(),
                });
            }
        }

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

        let mut objets_quete = Vec::new();
        for objet in &scene.objets_quete {
            let (sommets, indices) = geometrie::geometrie_cube(objet.dimensions, objet.couleur);
            let maillage = Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
            maillage.definir_contour(queue, false);
            let indicateur = scene.indicateurs_quete.as_ref().map(|config| {
                construire_indicateur_objectif(
                    &config.fleche_objet,
                    geometrie::geometrie_fleche,
                    device,
                    queue,
                    dispositions,
                )
            });
            objets_quete.push(ObjetVisuel {
                maillage,
                position: objet.position,
                indicateur,
            });
        }
        let objets_ramasses = vec![false; objets_quete.len()];

        let mut traces_poursuite = Vec::new();
        for trace in &scene.traces_poursuite {
            let couleur = [trace.couleur[0], trace.couleur[1], trace.couleur[2], 1.0];
            let mut particules = Vec::new();
            for particule in geometrie::geometrie_nuage_particules(
                trace.position,
                trace.rayon,
                trace.hauteur,
                trace.nombre_particules,
                TAILLE_PARTICULE,
                couleur,
            ) {
                let maillage = Maillage::nouveau(
                    device,
                    queue,
                    dispositions,
                    &particule.sommets,
                    &particule.indices,
                    None,
                );
                maillage.definir_emission(queue, true);
                maillage.definir_contour(queue, false);
                particules.push(ParticuleVisuelle {
                    maillage,
                    position: particule.position,
                    phase: particule.phase,
                });
            }
            let (sommets, indices) = geometrie::geometrie_anneau(
                trace.rayon_scan * 0.9,
                trace.rayon_scan,
                SEGMENTS_ANNEAU,
                couleur,
            );
            let anneau = Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
            anneau.definir_emission(queue, true);
            anneau.definir_deux_faces(queue, true);
            anneau.definir_contour(queue, false);
            traces_poursuite.push(TraceVisuelle {
                id: trace.id.clone(),
                position: trace.position,
                particules,
                anneau,
            });
        }
        let traces_visibles = vec![false; traces_poursuite.len()];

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
            direction_astre: scene.ambiance.astre_direction.to_array(),
            couleur_astre: scene.ambiance.astre_couleur.to_array(),
            ponctuelles,
            jour: scene.ambiance.jour,
        };

        let mut modeles = Vec::new();
        for modele in &scene.modeles {
            let chemin = chemin_asset(&modele.chemin);
            let gltf = ModeleGltf::charger(&chemin, device, queue, dispositions)
                .with_context(|| format!("chargement du modèle {}", modele.chemin))?;
            modeles.push((gltf, modele.position, modele.rotation_y));
        }

        let mut interlocuteurs_visuels = Vec::new();
        for placement in &scene.interlocuteurs {
            let definition = interlocuteurs.definition(&placement.id).ok_or_else(|| {
                anyhow::anyhow!("interlocuteur inconnu dans la scène: {}", placement.id)
            })?;
            let Some(chemin) = definition.modele.as_ref() else {
                continue;
            };
            let modele = ModeleGltf::charger(&chemin_asset(chemin), device, queue, dispositions)
                .with_context(|| format!("chargement du modèle {}", chemin))?;
            let monde = Mat4::from_translation(placement.position)
                * Mat4::from_rotation_y(placement.rotation_y);
            interlocuteurs_visuels.push((modele, monde));
        }

        let animation_joueur = AnimationPersonnage::nouvelle(ORIENTATION_INITIALE_JOUEUR);
        let animations_interlocuteurs = scene
            .interlocuteurs
            .iter()
            .filter(|placement| {
                interlocuteurs
                    .definition(&placement.id)
                    .is_some_and(|definition| definition.modele.is_some())
            })
            .map(|placement| AnimationPersonnage::nouvelle(placement.rotation_y))
            .collect();

        let mut indicateurs_quete = Vec::new();
        let mut index_visible = 0;
        for placement in &scene.interlocuteurs {
            let definition = interlocuteurs.definition(&placement.id).ok_or_else(|| {
                anyhow::anyhow!("interlocuteur inconnu dans la scène: {}", placement.id)
            })?;
            if definition.modele.is_none() {
                continue;
            }
            let index = index_visible;
            index_visible += 1;
            let Some(indicateur) = placement.indicateur_quete.as_ref() else {
                continue;
            };
            let Some(quete) = definition.quetes.first() else {
                continue;
            };
            let couleur = [
                indicateur.couleur[0],
                indicateur.couleur[1],
                indicateur.couleur[2],
                1.0,
            ];
            let (sommets, indices) = geometrie::geometrie_exclamation(indicateur.taille, couleur);
            let maillage = Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
            maillage.definir_emission(queue, true);
            maillage.definir_contour(queue, false);
            indicateurs_quete.push(IndicateurQueteVisuel {
                quete: quete.clone(),
                interlocuteur: index,
                maillage,
                decalage: indicateur.decalage,
            });
        }

        let indicateurs_visuels =
            scene
                .indicateurs_quete
                .as_ref()
                .map(|config| IndicateursVisuels {
                    fleche: construire_indicateur_objectif(
                        &config.fleche,
                        geometrie::geometrie_fleche,
                        device,
                        queue,
                        dispositions,
                    ),
                    coche: construire_indicateur_objectif(
                        &config.coche,
                        geometrie::geometrie_coche,
                        device,
                        queue,
                        dispositions,
                    ),
                    decalage_fleche: config.fleche.decalage,
                    decalage_fleche_objet: config.fleche_objet.decalage,
                    decalage_coche: config.coche.decalage,
                });

        Ok(Self {
            joueur,
            sol,
            boites,
            objets_quete,
            objets_ramasses,
            traces_poursuite,
            traces_visibles,
            scan: None,
            touffes,
            vent: scene.vent,
            temps_vent: 0.0,
            devantures,
            modeles,
            interlocuteurs: interlocuteurs_visuels,
            indicateurs_quete,
            indicateurs_visuels,
            objectifs_quietes: Vec::new(),
            temps_indicateurs: 0.0,
            ambiance,
            animation_joueur,
            animations_interlocuteurs,
        })
    }

    pub fn ambiance(&self) -> &Ambiance {
        &self.ambiance
    }

    pub fn mettre_a_jour_animations(
        &mut self,
        dt: f32,
        vitesse_joueur: Vec3,
        au_sol: bool,
        orientation_joueur: f32,
    ) {
        self.mettre_a_jour_vent(dt);
        self.temps_indicateurs =
            (self.temps_indicateurs + dt.max(0.0)) % transformation::PERIODE_REBOND_INDICATEUR;
        self.animation_joueur.mettre_a_jour_avec_orientation(
            dt,
            vitesse_joueur,
            au_sol,
            orientation_joueur,
        );
        for animation in &mut self.animations_interlocuteurs {
            animation.mettre_a_jour(dt, Vec3::ZERO, true);
        }
    }

    pub fn mettre_a_jour_vent(&mut self, dt: f32) {
        self.temps_vent += dt.max(0.0);
    }

    pub fn mettre_a_jour_pelouses(
        &mut self,
        dt: f32,
        position_joueur: Vec3,
        zones_actives: &[bool],
    ) {
        for touffe in &mut self.touffes {
            let zone_active = zones_actives.get(touffe.zone).copied().unwrap_or(false);
            touffe.etat.mettre_a_jour(
                touffe.position,
                position_joueur,
                zone_active,
                touffe.rayon_deformation,
                dt,
            );
        }
    }

    pub fn synchroniser_objets(&mut self, etats: &[bool]) {
        if etats.len() == self.objets_ramasses.len() {
            self.objets_ramasses.copy_from_slice(etats);
        }
    }

    pub fn synchroniser_traces(&mut self, etats: &[bool]) {
        if etats.len() == self.traces_visibles.len() {
            self.traces_visibles.copy_from_slice(etats);
        }
    }

    pub fn synchroniser_scan(&mut self, scan: Option<ScanPoursuite>) {
        self.scan = scan;
    }

    pub fn synchroniser_interlocuteurs(&mut self, etats: &[(Vec3, f32)]) {
        if self.interlocuteurs.len() != etats.len() {
            return;
        }
        for ((_, monde), (position, rotation_y)) in self.interlocuteurs.iter_mut().zip(etats) {
            *monde = Mat4::from_translation(*position) * Mat4::from_rotation_y(*rotation_y);
        }
    }

    pub fn synchroniser_objectifs(&mut self, objectifs: Vec<ObjectifQuete>) {
        self.objectifs_quietes = objectifs;
    }

    pub fn maillages(
        &self,
        position_joueur: Vec3,
        ids_acceptees: &HashSet<String>,
    ) -> Vec<(&Maillage, Mat4)> {
        let monde_joueur =
            Mat4::from_translation(position_joueur - Vec3::Y * DEMI_HAUTEUR_PERSONNAGE)
                * Mat4::from_rotation_y(self.animation_joueur.orientation());
        let rotations_joueur = rotations_pour_animation(&self.animation_joueur.angles());
        let mut rendus = vec![(&self.sol, Mat4::IDENTITY)];
        for (maillage, centre) in &self.boites {
            rendus.push((maillage, Mat4::from_translation(*centre)));
        }
        for (index, objet) in self.objets_quete.iter().enumerate() {
            if self.objets_ramasses.get(index).copied().unwrap_or(false) {
                continue;
            }
            rendus.push((&objet.maillage, Mat4::from_translation(objet.position)));
        }
        for (index, trace) in self.traces_poursuite.iter().enumerate() {
            if !self.traces_visibles.get(index).copied().unwrap_or(false) {
                continue;
            }
            for particule in &trace.particules {
                let oscillation = (self.temps_vent * 1.7 + particule.phase).sin() * 0.08;
                let monde = Mat4::from_translation(particule.position + Vec3::Y * oscillation)
                    * Mat4::from_rotation_y(self.temps_vent * 0.35 + particule.phase);
                rendus.push((&particule.maillage, monde));
            }
        }
        if let Some(scan) = &self.scan {
            if let Some(trace) = self
                .traces_poursuite
                .iter()
                .find(|trace| trace.id == scan.trace)
            {
                let (centre, hauteur) = transformation::transformation_scan(scan, trace.position);
                rendus.push((
                    &trace.anneau,
                    Mat4::from_translation(centre + Vec3::Y * hauteur),
                ));
            }
        }
        for touffe in &self.touffes {
            let monde = pelouse::transformation(
                touffe.position,
                touffe.rotation_y,
                self.temps_vent,
                touffe.phase,
                self.vent,
                &touffe.etat,
            );
            rendus.push((&touffe.maillage, monde));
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
        for (index, (modele, monde)) in self.interlocuteurs.iter().enumerate() {
            let animation = &self.animations_interlocuteurs[index];
            let rotations = rotations_pour_animation(&animation.angles());
            for (maillage, locale) in modele.maillages_avec_rotations(&rotations) {
                rendus.push((maillage, *monde * locale));
            }
        }
        for indicateur in &self.indicateurs_quete {
            if ids_acceptees.contains(&indicateur.quete) {
                continue;
            }
            let Some((_, monde)) = self.interlocuteurs.get(indicateur.interlocuteur) else {
                continue;
            };
            let monde_indicateur = *monde * Mat4::from_translation(indicateur.decalage);
            rendus.push((&indicateur.maillage, monde_indicateur));
        }
        if let Some(visuels) = &self.indicateurs_visuels {
            for objectif in &self.objectifs_quietes {
                let (maillage, decalage, rebond) = if objectif.terminee {
                    (&visuels.coche, visuels.decalage_coche, Vec3::ZERO)
                } else if objectif.cible_au_sol {
                    let Some(index) = objectif.index_objet else {
                        continue;
                    };
                    let Some(objet) = self.objets_quete.get(index) else {
                        continue;
                    };
                    let Some(maillage) = objet.indicateur.as_ref() else {
                        continue;
                    };
                    (
                        maillage,
                        visuels.decalage_fleche_objet,
                        transformation::transformation_indicateur(self.temps_indicateurs),
                    )
                } else {
                    (
                        &visuels.fleche,
                        visuels.decalage_fleche,
                        transformation::transformation_indicateur(self.temps_indicateurs),
                    )
                };
                rendus.push((
                    maillage,
                    Mat4::from_translation(objectif.position + decalage + rebond),
                ));
            }
        }
        for (maillage, locale) in self.joueur.maillages_avec_rotations(&rotations_joueur) {
            rendus.push((maillage, monde_joueur * locale));
        }
        rendus
    }
}

fn construire_indicateur_objectif(
    config: &IndicateurQuete,
    geometrie: GeometrieIndicateur,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &Dispositions,
) -> Maillage {
    let couleur = [config.couleur[0], config.couleur[1], config.couleur[2], 1.0];
    let (sommets, indices) = geometrie(config.taille, couleur);
    let maillage = Maillage::nouveau(device, queue, dispositions, &sommets, &indices, None);
    maillage.definir_emission(queue, true);
    maillage.definir_contour(queue, true);
    maillage
}

fn rotations_pour_animation(angles: &AnglesPieces) -> RotationsLocales {
    let mut rotations = RotationsLocales::default();
    rotations.insert("torse".to_owned(), Mat4::from_rotation_z(angles.torse));
    rotations.insert("tete".to_owned(), Mat4::from_rotation_z(angles.tete));
    rotations.insert(
        "bras_gauche".to_owned(),
        Mat4::from_rotation_x(angles.bras_gauche),
    );
    rotations.insert(
        "bras_droit".to_owned(),
        Mat4::from_rotation_x(angles.bras_droit),
    );
    rotations.insert(
        "jambe_gauche".to_owned(),
        Mat4::from_rotation_x(angles.jambe_gauche),
    );
    rotations.insert(
        "jambe_droit".to_owned(),
        Mat4::from_rotation_x(angles.jambe_droit),
    );
    rotations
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

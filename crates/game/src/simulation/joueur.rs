use std::f32::consts::TAU;

use glam::Vec3;
use rapier3d::control::{EffectiveCharacterMovement, KinematicCharacterController};
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::{ColliderBuilder, ColliderHandle};
use rapier3d::math::Pose;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::pipeline::QueryFilter;
use rapier3d::prelude::RigidBodyBuilder;

use super::interlocuteurs::PORTEE_INTERACTION;
use super::{Entrees, DEMI_HAUTEUR_PERSONNAGE, ORIENTATION_INITIALE_JOUEUR, RAYON_PERSONNAGE};
use crate::simulation::GRAVITE;

const VITESSE_DEPLACEMENT: f32 = 3.0;
const VITESSE_PILOTE_AUTOMATIQUE: f32 = VITESSE_DEPLACEMENT * 1.5;
const DELAI_PILOTE_AUTOMATIQUE: f32 = 15.0;
const DISTANCE_ARRET_PILOTE: f32 = PORTEE_INTERACTION * 0.75;
const VITESSE_ROTATION: f32 = 2.8;
const DELAI_DOUBLE_APPUI: f32 = 0.3;

#[derive(Clone, Debug, PartialEq)]
struct TrajetJoueur {
    quete: String,
    destination: Vec3,
    temps: f32,
}

pub struct GestionnaireJoueur {
    corps: RigidBodyHandle,
    controleur: KinematicCharacterController,
    vitesse_verticale: f32,
    vitesse_horizontale: Vec3,
    au_sol: bool,
    orientation: f32,
    gauche_precedente: bool,
    droite_precedente: bool,
    dernier_appui_gauche: Option<f32>,
    dernier_appui_droite: Option<f32>,
    lateral_gauche: bool,
    lateral_droite: bool,
    temps: f32,
    trajet: Option<TrajetJoueur>,
}

impl GestionnaireJoueur {
    pub fn nouveau(physique: &mut PhysicsWorld, position: Vec3) -> Self {
        let corps = physique.bodies.insert(
            RigidBodyBuilder::kinematic_position_based()
                .translation(position)
                .build(),
        );
        physique.colliders.insert_with_parent(
            ColliderBuilder::capsule_y(
                DEMI_HAUTEUR_PERSONNAGE - RAYON_PERSONNAGE,
                RAYON_PERSONNAGE,
            ),
            corps,
            &mut physique.bodies,
        );

        Self {
            corps,
            controleur: KinematicCharacterController::default(),
            vitesse_verticale: 0.0,
            vitesse_horizontale: Vec3::ZERO,
            au_sol: false,
            orientation: ORIENTATION_INITIALE_JOUEUR,
            gauche_precedente: false,
            droite_precedente: false,
            dernier_appui_gauche: None,
            dernier_appui_droite: None,
            lateral_gauche: false,
            lateral_droite: false,
            temps: 0.0,
            trajet: None,
        }
    }

    pub fn position(&self, physique: &PhysicsWorld) -> Vec3 {
        physique.bodies[self.corps].translation()
    }

    pub fn collider(&self, physique: &PhysicsWorld) -> ColliderHandle {
        self.collider_du_corps(physique)
    }

    pub fn au_sol(&self) -> bool {
        self.au_sol
    }

    pub fn vitesse_horizontale(&self) -> Vec3 {
        self.vitesse_horizontale
    }

    pub fn definir_trajet(&mut self, quete: String, destination: Vec3) {
        self.trajet = Some(TrajetJoueur {
            quete,
            destination,
            temps: 0.0,
        });
    }

    pub fn trajet_actif(&self) -> bool {
        self.trajet.is_some()
    }

    pub fn trajet_quete(&self) -> Option<&str> {
        self.trajet.as_ref().map(|trajet| trajet.quete.as_str())
    }

    pub fn actualiser_destination(&mut self, destination: Vec3) {
        if let Some(trajet) = &mut self.trajet {
            trajet.destination = destination;
        }
    }

    pub fn annuler_trajet(&mut self) {
        self.trajet = None;
    }

    pub fn orientation(&self) -> f32 {
        self.orientation
    }

    pub(super) fn definir_orientation(&mut self, orientation: f32) {
        self.orientation = orientation.rem_euclid(TAU);
    }

    pub fn teleporter(&mut self, physique: &mut PhysicsWorld, position: Vec3) {
        self.trajet = None;
        self.vitesse_verticale = 0.0;
        self.vitesse_horizontale = Vec3::ZERO;
        self.au_sol = false;
        // Application immédiate : set_next_kinematic_position serait écrasé
        // par le prochain deplacer (position committée + translation).
        physique.bodies[self.corps].set_translation(position, true);
    }

    pub fn deplacer(&mut self, physique: &mut PhysicsWorld, entrees: &Entrees, dt: f32) {
        let mouvement_manuel =
            entrees.avancer || entrees.reculer || entrees.gauche || entrees.droite;
        if mouvement_manuel {
            self.annuler_trajet();
        }
        self.mettre_a_jour_controles(entrees, dt);
        let (direction_horizontale, vitesse_deplacement) =
            self.direction_et_vitesse(physique, entrees, dt);

        if self.au_sol {
            self.vitesse_verticale = 0.0;
        } else {
            self.vitesse_verticale -= GRAVITE * dt;
        }

        let deplacement_souhaite = direction_horizontale * vitesse_deplacement * dt
            + Vec3::Y * self.vitesse_verticale * dt;

        let sortie = self.deplacer_forme(physique, deplacement_souhaite, dt);
        self.au_sol = sortie.grounded;
        self.vitesse_horizontale = if dt > 0.0 {
            Vec3::new(sortie.translation.x, 0.0, sortie.translation.z) / dt
        } else {
            Vec3::ZERO
        };

        let corps = &mut physique.bodies[self.corps];
        let position_actuelle = corps.translation();
        corps.set_next_kinematic_position(Pose::from_translation(
            position_actuelle + sortie.translation,
        ));
    }

    fn mettre_a_jour_controles(&mut self, entrees: &Entrees, dt: f32) {
        let dt = dt.max(0.0);
        self.temps += dt;

        if !entrees.gauche {
            self.lateral_gauche = false;
        }
        if !entrees.droite {
            self.lateral_droite = false;
        }

        if entrees.gauche && !self.gauche_precedente {
            let temps = self.temps;
            if enregistrer_appui(&mut self.dernier_appui_gauche, temps) {
                self.lateral_gauche = true;
            }
        }
        if entrees.droite && !self.droite_precedente {
            let temps = self.temps;
            if enregistrer_appui(&mut self.dernier_appui_droite, temps) {
                self.lateral_droite = true;
            }
        }

        let rotation_gauche = entrees.gauche && !self.lateral_gauche;
        let rotation_droite = entrees.droite && !self.lateral_droite;
        let rotation = (rotation_gauche as i32 - rotation_droite as i32) as f32;
        self.orientation = (self.orientation + rotation * VITESSE_ROTATION * dt).rem_euclid(TAU);

        self.gauche_precedente = entrees.gauche;
        self.droite_precedente = entrees.droite;
    }

    fn direction_et_vitesse(
        &mut self,
        physique: &PhysicsWorld,
        entrees: &Entrees,
        dt: f32,
    ) -> (Vec3, f32) {
        if let Some(mut trajet) = self.trajet.clone() {
            trajet.temps += dt.max(0.0);
            if trajet.temps >= DELAI_PILOTE_AUTOMATIQUE {
                self.annuler_trajet();
            } else {
                self.trajet = Some(trajet.clone());
                let position = self.position(physique);
                let ecart = trajet.destination - position;
                let distance = Vec3::new(ecart.x, 0.0, ecart.z).length();
                if distance <= DISTANCE_ARRET_PILOTE {
                    self.annuler_trajet();
                } else {
                    self.orientation = ecart.x.atan2(ecart.z).rem_euclid(TAU);
                    return (
                        Vec3::new(ecart.x, 0.0, ecart.z).normalize(),
                        VITESSE_PILOTE_AUTOMATIQUE,
                    );
                }
            }
        }
        (self.direction_horizontale(entrees), VITESSE_DEPLACEMENT)
    }

    fn direction_horizontale(&self, entrees: &Entrees) -> Vec3 {
        let avant = Vec3::new(self.orientation.sin(), 0.0, self.orientation.cos());
        let droite = Vec3::new(-self.orientation.cos(), 0.0, self.orientation.sin());
        let longitudinal = (entrees.avancer as i32 - entrees.reculer as i32) as f32;
        let lateral = ((entrees.droite && self.lateral_droite) as i32
            - (entrees.gauche && self.lateral_gauche) as i32) as f32;
        let direction = avant * longitudinal + droite * lateral;
        if direction.length_squared() > 0.0 {
            direction.normalize()
        } else {
            direction
        }
    }

    fn deplacer_forme(
        &self,
        physique: &PhysicsWorld,
        deplacement_souhaite: Vec3,
        dt: f32,
    ) -> EffectiveCharacterMovement {
        let forme = self.forme(physique);
        let pose = Pose::from_translation(physique.bodies[self.corps].translation());
        let requetes = physique.query_pipeline_with_filter(
            QueryFilter::default()
                .exclude_rigid_body(self.corps)
                .exclude_sensors(),
        );
        self.controleur
            .move_shape(dt, &requetes, forme, &pose, deplacement_souhaite, |_| {})
    }

    fn forme<'a>(&self, physique: &'a PhysicsWorld) -> &'a dyn rapier3d::geometry::Shape {
        let collider = physique
            .colliders
            .get(self.collider_du_corps(physique))
            .expect("collider du personnage");
        collider.shape()
    }

    fn collider_du_corps(&self, physique: &PhysicsWorld) -> rapier3d::geometry::ColliderHandle {
        physique.bodies[self.corps]
            .colliders()
            .first()
            .copied()
            .expect("le personnage possède un collider")
    }
}

fn enregistrer_appui(dernier_appui: &mut Option<f32>, temps: f32) -> bool {
    if let Some(precedent) = *dernier_appui {
        if temps - precedent <= DELAI_DOUBLE_APPUI {
            *dernier_appui = None;
            return true;
        }
    }
    *dernier_appui = Some(temps);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn pilote_automatique_avance_vers_la_destination() {
        let mut physique = PhysicsWorld::new();
        let mut joueur = GestionnaireJoueur::nouveau(&mut physique, Vec3::new(0.0, 0.6, 0.0));
        joueur.au_sol = true;
        joueur.definir_trajet("poursuite_rebelle".to_owned(), Vec3::new(10.0, 0.6, 0.0));
        let depart = joueur.position(&physique);

        for _ in 0..30 {
            joueur.deplacer(&mut physique, &Entrees::default(), DT);
            physique.step();
        }

        let position = joueur.position(&physique);
        assert!(position.x > depart.x + 0.5);
        assert!(joueur.vitesse_horizontale().length() > 3.0);
        assert!(joueur.trajet_actif());
    }

    #[test]
    fn mouvement_manuel_annule_le_pilote_automatique() {
        let mut physique = PhysicsWorld::new();
        let mut joueur = GestionnaireJoueur::nouveau(&mut physique, Vec3::new(0.0, 0.6, 0.0));
        joueur.definir_trajet("poursuite_rebelle".to_owned(), Vec3::new(10.0, 0.6, 0.0));

        joueur.deplacer(
            &mut physique,
            &Entrees {
                avancer: true,
                ..Default::default()
            },
            DT,
        );

        assert!(!joueur.trajet_actif());
    }

    #[test]
    fn pilote_automatique_s_arrete_dans_la_portee() {
        let mut physique = PhysicsWorld::new();
        let mut joueur = GestionnaireJoueur::nouveau(&mut physique, Vec3::ZERO);
        joueur.definir_trajet("poursuite_rebelle".to_owned(), Vec3::new(1.0, 0.0, 0.0));

        joueur.deplacer(&mut physique, &Entrees::default(), DT);

        assert!(!joueur.trajet_actif());
    }

    #[test]
    fn pilote_automatique_respecte_les_collisions() {
        let mut physique = PhysicsWorld::new();
        let sol = physique.bodies.insert(
            RigidBodyBuilder::fixed()
                .translation(Vec3::new(0.0, -0.5, 0.0))
                .build(),
        );
        physique.colliders.insert_with_parent(
            ColliderBuilder::cuboid(10.0, 0.5, 10.0),
            sol,
            &mut physique.bodies,
        );
        let obstacle = physique.bodies.insert(
            RigidBodyBuilder::fixed()
                .translation(Vec3::new(2.0, 0.6, 0.0))
                .build(),
        );
        physique.colliders.insert_with_parent(
            ColliderBuilder::cuboid(0.5, 1.0, 10.0),
            obstacle,
            &mut physique.bodies,
        );
        let mut joueur = GestionnaireJoueur::nouveau(&mut physique, Vec3::new(0.0, 0.6, 0.0));
        joueur.definir_trajet("poursuite_rebelle".to_owned(), Vec3::new(10.0, 0.6, 0.0));

        for _ in 0..60 {
            joueur.deplacer(&mut physique, &Entrees::default(), DT);
            physique.step();
        }

        let position = joueur.position(&physique);
        assert!(position.x < 2.0, "position inattendue: {position:?}");
    }

    #[test]
    fn pilote_automatique_s_arrete_apres_le_timeout() {
        let mut physique = PhysicsWorld::new();
        let mut joueur = GestionnaireJoueur::nouveau(&mut physique, Vec3::ZERO);
        joueur.trajet = Some(TrajetJoueur {
            quete: "poursuite_rebelle".to_owned(),
            destination: Vec3::new(10.0, 0.0, 0.0),
            temps: DELAI_PILOTE_AUTOMATIQUE - DT * 0.5,
        });

        joueur.deplacer(&mut physique, &Entrees::default(), DT);

        assert!(!joueur.trajet_actif());
    }
}

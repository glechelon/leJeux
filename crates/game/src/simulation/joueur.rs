use std::f32::consts::TAU;

use glam::Vec3;
use rapier3d::control::{EffectiveCharacterMovement, KinematicCharacterController};
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::{ColliderBuilder, ColliderHandle};
use rapier3d::math::Pose;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::pipeline::QueryFilter;
use rapier3d::prelude::RigidBodyBuilder;

use super::{Entrees, DEMI_HAUTEUR_PERSONNAGE, ORIENTATION_INITIALE_JOUEUR, RAYON_PERSONNAGE};
use crate::simulation::GRAVITE;

const VITESSE_DEPLACEMENT: f32 = 3.0;
const VITESSE_ROTATION: f32 = 2.8;
const DELAI_DOUBLE_APPUI: f32 = 0.3;

pub struct Joueur {
    corps: RigidBodyHandle,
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
}

impl Joueur {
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

    pub fn orientation(&self) -> f32 {
        self.orientation
    }

    pub(super) fn definir_orientation(&mut self, orientation: f32) {
        self.orientation = orientation.rem_euclid(TAU);
    }

    pub fn teleporter(&mut self, physique: &mut PhysicsWorld, position: Vec3) {
        self.vitesse_verticale = 0.0;
        self.vitesse_horizontale = Vec3::ZERO;
        self.au_sol = false;
        // Application immédiate : set_next_kinematic_position serait écrasé
        // par le prochain deplacer (position committée + translation).
        physique.bodies[self.corps].set_translation(position, true);
    }

    pub fn deplacer(
        &mut self,
        physique: &mut PhysicsWorld,
        controleur: &KinematicCharacterController,
        entrees: &Entrees,
        dt: f32,
    ) {
        self.mettre_a_jour_controles(entrees, dt);
        let direction_horizontale = self.direction_horizontale(entrees);

        if self.au_sol {
            self.vitesse_verticale = 0.0;
        } else {
            self.vitesse_verticale -= GRAVITE * dt;
        }

        let deplacement_souhaite = direction_horizontale * VITESSE_DEPLACEMENT * dt
            + Vec3::Y * self.vitesse_verticale * dt;

        let sortie = self.deplacer_forme(physique, controleur, deplacement_souhaite, dt);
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
        controleur: &KinematicCharacterController,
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
        controleur.move_shape(dt, &requetes, forme, &pose, deplacement_souhaite, |_| {})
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

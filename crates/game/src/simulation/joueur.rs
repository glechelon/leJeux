use glam::Vec3;
use rapier3d::control::{EffectiveCharacterMovement, KinematicCharacterController};
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::ColliderBuilder;
use rapier3d::math::Pose;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::pipeline::QueryFilter;
use rapier3d::prelude::RigidBodyBuilder;

use super::{Entrees, DEMI_HAUTEUR_PERSONNAGE, RAYON_PERSONNAGE};
use crate::simulation::GRAVITE;

const VITESSE_DEPLACEMENT: f32 = 3.0;

pub struct Joueur {
    corps: RigidBodyHandle,
    vitesse_verticale: f32,
    vitesse_horizontale: Vec3,
    au_sol: bool,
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
        }
    }

    pub fn position(&self, physique: &PhysicsWorld) -> Vec3 {
        physique.bodies[self.corps].translation()
    }

    pub fn au_sol(&self) -> bool {
        self.au_sol
    }

    pub fn vitesse_horizontale(&self) -> Vec3 {
        self.vitesse_horizontale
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
        azimut_camera: f32,
        dt: f32,
    ) {
        let direction_horizontale = self.direction_horizontale(entrees, azimut_camera);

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

    fn deplacer_forme(
        &self,
        physique: &PhysicsWorld,
        controleur: &KinematicCharacterController,
        deplacement_souhaite: Vec3,
        dt: f32,
    ) -> EffectiveCharacterMovement {
        let forme = self.forme(physique);
        let pose = Pose::from_translation(physique.bodies[self.corps].translation());
        let requetes = physique
            .query_pipeline_with_filter(QueryFilter::default().exclude_rigid_body(self.corps));
        controleur.move_shape(dt, &requetes, forme, &pose, deplacement_souhaite, |_| {})
    }

    fn forme<'a>(&self, physique: &'a PhysicsWorld) -> &'a dyn rapier3d::geometry::Shape {
        let collider = physique
            .colliders
            .get(self.collider_du_corps(physique))
            .expect("collider du personnage");
        collider.shape()
    }

    fn direction_horizontale(&self, entrees: &Entrees, azimut_camera: f32) -> Vec3 {
        let avant = -Vec3::new(azimut_camera.sin(), 0.0, azimut_camera.cos());
        let droite = avant.cross(Vec3::Y);
        let direction = avant * (entrees.avancer as i32 - entrees.reculer as i32) as f32
            + droite * (entrees.droite as i32 - entrees.gauche as i32) as f32;
        if direction.length_squared() > 0.0 {
            direction.normalize()
        } else {
            direction
        }
    }

    fn collider_du_corps(&self, physique: &PhysicsWorld) -> rapier3d::geometry::ColliderHandle {
        physique.bodies[self.corps]
            .colliders()
            .first()
            .copied()
            .expect("le personnage possède un collider")
    }
}

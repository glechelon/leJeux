use glam::Vec3;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::prelude::{ColliderBuilder, RigidBodyBuilder};

pub const DEMI_COTE_SOL: f32 = 8.0;

/// Boîte alignée sur les axes : centre et demi-dimensions.
pub struct Boite {
    pub centre: Vec3,
    pub demi_dimensions: Vec3,
}

pub const OBSTACLES: &[Boite] = &[
    // Mur au nord du point de départ
    Boite {
        centre: Vec3::new(0.0, 1.0, -3.0),
        demi_dimensions: Vec3::new(2.0, 1.0, 0.25),
    },
    // Quelques caisses
    Boite {
        centre: Vec3::new(2.0, 0.4, 1.0),
        demi_dimensions: Vec3::new(0.4, 0.4, 0.4),
    },
    Boite {
        centre: Vec3::new(-2.5, 0.4, 0.5),
        demi_dimensions: Vec3::new(0.4, 0.4, 0.4),
    },
];

pub fn installer_scene(physique: &mut PhysicsWorld) {
    let corps_sol = physique.bodies.insert(
        RigidBodyBuilder::fixed()
            .translation(Vec3::new(0.0, -0.5, 0.0))
            .build(),
    );
    physique.colliders.insert_with_parent(
        ColliderBuilder::cuboid(DEMI_COTE_SOL, 0.5, DEMI_COTE_SOL),
        corps_sol,
        &mut physique.bodies,
    );

    for boite in OBSTACLES {
        let corps = physique
            .bodies
            .insert(RigidBodyBuilder::fixed().translation(boite.centre).build());
        physique.colliders.insert_with_parent(
            ColliderBuilder::cuboid(
                boite.demi_dimensions.x,
                boite.demi_dimensions.y,
                boite.demi_dimensions.z,
            ),
            corps,
            &mut physique.bodies,
        );
    }
}

/// Distance horizontale du point donné à la face sud du mur (le premier
/// obstacle de OBSTACLES), celle que croise un personnage venant du sud.
pub fn distance_mur(position: Vec3) -> f32 {
    let mur = &OBSTACLES[0];
    let limite = mur.centre.z + mur.demi_dimensions.z;
    (position.z - limite).abs()
}

use anyhow::Context;
use glam::Vec3;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::prelude::{ColliderBuilder, RigidBodyBuilder};
use serde::Deserialize;

pub const CHEMIN_SCENE: &str = "scenes/cyberpunk.ron";

#[derive(Deserialize)]
#[serde(rename = "Scene", deny_unknown_fields)]
struct DonneesScene {
    sol: DonneesSol,
    mur_reference: DonneesBoite,
    boites: Vec<DonneesBoite>,
    #[serde(default)]
    modeles: Vec<DonneesModele>,
    #[serde(default)]
    rebelle: Option<DonneesRebelle>,
    #[serde(default)]
    pnj: Option<DonneesPnj>,
}

#[derive(Deserialize)]
#[serde(rename = "Sol", deny_unknown_fields)]
struct DonneesSol {
    demi_dimensions: [f32; 3],
    couleur: [f32; 4],
}

#[derive(Deserialize)]
#[serde(rename = "Boite", deny_unknown_fields)]
struct DonneesBoite {
    centre: [f32; 3],
    demi_dimensions: [f32; 3],
    couleur: [f32; 4],
}

#[derive(Deserialize)]
#[serde(rename = "Modele", deny_unknown_fields)]
struct DonneesModele {
    chemin: String,
    position: [f32; 3],
    #[serde(default)]
    rotation_y_degres: f32,
    demi_dimensions_collision: Option<[f32; 3]>,
}

#[derive(Deserialize)]
#[serde(rename = "Rebelle", deny_unknown_fields)]
struct DonneesRebelle {
    position: [f32; 3],
    #[serde(default)]
    rotation_y_degres: f32,
    #[serde(default)]
    repliques: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Pnj", deny_unknown_fields)]
struct DonneesPnj {
    position: [f32; 3],
    #[serde(default)]
    rotation_y_degres: f32,
    modele: String,
    repliques: Vec<String>,
}

#[derive(Clone, Copy)]
pub struct Boite {
    pub centre: Vec3,
    pub demi_dimensions: Vec3,
    pub couleur: [f32; 4],
}

pub struct Sol {
    pub demi_dimensions: Vec3,
    pub couleur: [f32; 4],
}

pub struct ModeleScene {
    pub chemin: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub demi_dimensions_collision: Option<Vec3>,
}

pub struct Rebelle {
    pub position: Vec3,
    pub rotation_y: f32,
    pub repliques: Vec<String>,
}

pub struct Pnj {
    pub position: Vec3,
    pub rotation_y: f32,
    pub modele: String,
    pub repliques: Vec<String>,
}

pub struct SceneDonnees {
    pub sol: Sol,
    pub mur_reference: Boite,
    pub boites: Vec<Boite>,
    pub modeles: Vec<ModeleScene>,
    pub rebelle: Option<Rebelle>,
    pub pnj: Option<Pnj>,
}

impl SceneDonnees {
    pub fn embarquee() -> &'static str {
        include_str!("../../../../assets/scenes/cyberpunk.ron")
    }

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: DonneesScene =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("scène illisible: {e}"))?;
        Ok(Self {
            sol: Sol {
                demi_dimensions: donnees.sol.demi_dimensions.into(),
                couleur: donnees.sol.couleur,
            },
            mur_reference: Boite::depuis(&donnees.mur_reference),
            boites: donnees.boites.iter().map(Boite::depuis).collect(),
            modeles: donnees
                .modeles
                .iter()
                .map(|m| ModeleScene {
                    chemin: m.chemin.clone(),
                    position: m.position.into(),
                    rotation_y: m.rotation_y_degres.to_radians(),
                    demi_dimensions_collision: m.demi_dimensions_collision.map(Into::into),
                })
                .collect(),
            rebelle: donnees.rebelle.map(|r| Rebelle {
                position: r.position.into(),
                rotation_y: r.rotation_y_degres.to_radians(),
                repliques: r.repliques,
            }),
            pnj: donnees.pnj.map(|p| Pnj {
                position: p.position.into(),
                rotation_y: p.rotation_y_degres.to_radians(),
                modele: p.modele,
                repliques: p.repliques,
            }),
        })
    }

    pub fn charger() -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset(CHEMIN_SCENE);
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte)
    }
}

impl Boite {
    fn depuis(donnees: &DonneesBoite) -> Self {
        Self {
            centre: donnees.centre.into(),
            demi_dimensions: donnees.demi_dimensions.into(),
            couleur: donnees.couleur,
        }
    }
}

pub fn installer_scene(scene: &SceneDonnees, physique: &mut PhysicsWorld) {
    let corps_sol = physique.bodies.insert(
        RigidBodyBuilder::fixed()
            .translation(Vec3::new(0.0, -scene.sol.demi_dimensions.y, 0.0))
            .build(),
    );
    physique.colliders.insert_with_parent(
        ColliderBuilder::cuboid(
            scene.sol.demi_dimensions.x,
            scene.sol.demi_dimensions.y,
            scene.sol.demi_dimensions.z,
        ),
        corps_sol,
        &mut physique.bodies,
    );

    for boite in scene.toutes_les_boites_solides() {
        ajouter_cuboid_fixe(physique, boite.centre, boite.demi_dimensions);
    }

    for modele in &scene.modeles {
        if let Some(demi_dimensions) = modele.demi_dimensions_collision {
            ajouter_cuboid_fixe(physique, modele.position, demi_dimensions);
        }
    }

    if let Some(rebelle) = &scene.rebelle {
        ajouter_cuboid_fixe(
            physique,
            rebelle.position + Vec3::Y * 0.9,
            Vec3::new(0.3, 0.9, 0.3),
        );
    }

    if let Some(pnj) = &scene.pnj {
        ajouter_cuboid_fixe(
            physique,
            pnj.position + Vec3::Y * 0.9,
            Vec3::new(0.3, 0.9, 0.3),
        );
    }
}

fn ajouter_cuboid_fixe(physique: &mut PhysicsWorld, centre: Vec3, demi_dimensions: Vec3) {
    let corps = physique
        .bodies
        .insert(RigidBodyBuilder::fixed().translation(centre).build());
    physique.colliders.insert_with_parent(
        ColliderBuilder::cuboid(demi_dimensions.x, demi_dimensions.y, demi_dimensions.z),
        corps,
        &mut physique.bodies,
    );
}

impl SceneDonnees {
    pub fn toutes_les_boites_solides(&self) -> impl Iterator<Item = &Boite> {
        std::iter::once(&self.mur_reference).chain(self.boites.iter())
    }
}

/// Distance horizontale du point donné à la face sud du mur de référence,
/// celle que croise un personnage venant du sud.
pub fn distance_mur(position: Vec3, mur: &Boite) -> f32 {
    let limite = mur.centre.z + mur.demi_dimensions.z;
    (position.z - limite).abs()
}

#[cfg(test)]
mod tests;

use super::{DEMI_HAUTEUR_PERSONNAGE, RAYON_PERSONNAGE};
use anyhow::Context;
use glam::Vec3;
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::ColliderHandle;
use rapier3d::pipeline::PhysicsWorld;
use rapier3d::prelude::{ActiveCollisionTypes, ColliderBuilder, RigidBodyBuilder};
use serde::Deserialize;

use crate::palette::{CouleurRgb, CouleurRgba, Palette};

pub const CHEMIN_SCENE: &str = "scenes/cyberpunk.ron";
pub const CHEMIN_PRAIRIE: &str = "scenes/prairie.ron";
pub const CHEMIN_QUETES: &str = "quêtes.ron";

fn defaut_vrai() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(rename = "Scene", deny_unknown_fields)]
struct DonneesScene {
    joueur_modele: String,
    sol: DonneesSol,
    boites: Vec<DonneesBoite>,
    #[serde(default)]
    pelouses: Vec<DonneesPelouse>,
    #[serde(default)]
    vent: DonneesVent,
    ambiance: DonneesAmbiance,
    #[serde(default)]
    devantures: Vec<DonneesDevanture>,
    #[serde(default)]
    modeles: Vec<DonneesModele>,
    #[serde(default)]
    interlocuteurs: Vec<DonneesInterlocuteur>,
    #[serde(default)]
    objets_quete: Vec<DonneesObjetQuete>,
}

#[derive(Deserialize)]
#[serde(rename = "Quetes", deny_unknown_fields)]
struct DonneesQuetes {
    quetes: Vec<DonneesQuete>,
}

#[derive(Deserialize)]
#[serde(rename = "Quete", deny_unknown_fields)]
struct DonneesQuete {
    id: String,
    #[serde(default)]
    repliques_offre: Vec<String>,
    #[serde(default)]
    objets_requis: usize,
    #[serde(default)]
    repliques_en_cours: Vec<String>,
    #[serde(default)]
    repliques_validation: Vec<String>,
    #[serde(default)]
    repliques_terminees: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Ambiance", deny_unknown_fields)]
struct DonneesAmbiance {
    ambiant: CouleurRgb,
    #[serde(alias = "lune_direction")]
    astre_direction: [f32; 3],
    #[serde(alias = "lune_couleur")]
    astre_couleur: CouleurRgb,
    #[serde(default)]
    jour: bool,
}

#[derive(Deserialize)]
#[serde(rename = "Devanture", deny_unknown_fields)]
struct DonneesDevanture {
    centre: [f32; 3],
    largeur: f32,
    hauteur: f32,
    #[serde(default)]
    rotation_y_degres: f32,
    texture: String,
    couleur: CouleurRgb,
    #[serde(default = "defaut_vrai")]
    emissif: bool,
    lumiere: Option<DonneesLumiereNeon>,
}

#[derive(Deserialize)]
#[serde(rename = "LumiereNeon", deny_unknown_fields)]
struct DonneesLumiereNeon {
    portee: f32,
    intensite: f32,
}

#[derive(Deserialize)]
#[serde(rename = "Sol", deny_unknown_fields)]
struct DonneesSol {
    demi_dimensions: [f32; 3],
    couleur: CouleurRgba,
    #[serde(default)]
    texture: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename = "Boite", deny_unknown_fields)]
struct DonneesBoite {
    centre: [f32; 3],
    demi_dimensions: [f32; 3],
    couleur: CouleurRgba,
    #[serde(default)]
    texture: Option<String>,
    #[serde(default = "defaut_vrai")]
    collision: bool,
    #[serde(default = "defaut_vrai")]
    visuel: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename = "Vent", deny_unknown_fields)]
struct DonneesVent {
    #[serde(default)]
    vitesse: f32,
    #[serde(default)]
    amplitude: f32,
}

#[derive(Deserialize)]
#[serde(rename = "Pelouse", deny_unknown_fields)]
struct DonneesPelouse {
    centre: [f32; 3],
    dimensions: [f32; 3],
    taille_touffe: [f32; 3],
    nombre_touffes: usize,
    couleur: CouleurRgba,
    rayon_deformation: f32,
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
#[serde(rename = "EtapeInterlocuteur", deny_unknown_fields)]
struct DonneesEtapeInterlocuteur {
    position: [f32; 3],
    #[serde(default)]
    rotation_y_degres: f32,
    #[serde(default)]
    repliques: Vec<String>,
    #[serde(default)]
    capture: bool,
}

#[derive(Deserialize)]
#[serde(rename = "IndicateurQuete", deny_unknown_fields)]
struct DonneesIndicateurQuete {
    decalage: [f32; 3],
    taille: f32,
    couleur: CouleurRgb,
}

#[derive(Deserialize)]
#[serde(rename = "ObjetQuete", deny_unknown_fields)]
struct DonneesObjetQuete {
    position: [f32; 3],
    dimensions: [f32; 3],
    couleur: CouleurRgba,
    quete: String,
}

#[derive(Deserialize)]
#[serde(rename = "Interlocuteur", deny_unknown_fields)]
struct DonneesInterlocuteur {
    nom: String,
    position: [f32; 3],
    #[serde(default)]
    rotation_y_degres: f32,
    modele: Option<String>,
    #[serde(default)]
    repliques: Vec<String>,
    #[serde(default)]
    repliques_verrouillees: Vec<String>,
    #[serde(default)]
    etapes: Vec<DonneesEtapeInterlocuteur>,
    #[serde(default)]
    quetes: Vec<String>,
    #[serde(default)]
    requiert_quete: Option<String>,
    #[serde(default)]
    indicateur_quete: Option<DonneesIndicateurQuete>,
}

#[derive(Clone)]
pub struct Boite {
    pub centre: Vec3,
    pub demi_dimensions: Vec3,
    pub couleur: [f32; 4],
    pub texture: Option<String>,
    pub collision: bool,
    pub visuel: bool,
}

#[derive(Clone, Copy)]
pub struct VentScene {
    pub vitesse: f32,
    pub amplitude: f32,
}

pub struct PelouseScene {
    pub centre: Vec3,
    pub dimensions: Vec3,
    pub taille_touffe: Vec3,
    pub nombre_touffes: usize,
    pub couleur: [f32; 4],
    pub rayon_deformation: f32,
}

#[derive(Clone)]
pub struct ObjetQueteScene {
    pub position: Vec3,
    pub dimensions: Vec3,
    pub couleur: [f32; 4],
    pub quete: String,
}

#[derive(Clone)]
pub struct QueteScene {
    pub id: String,
    pub repliques_offre: Vec<String>,
    pub objets_requis: usize,
    pub repliques_en_cours: Vec<String>,
    pub repliques_validation: Vec<String>,
    pub repliques_terminees: Vec<String>,
}

pub struct QuetesDonnees {
    pub quetes: Vec<QueteScene>,
}

impl QuetesDonnees {
    pub fn embarquees() -> anyhow::Result<Self> {
        Self::analyser(include_str!("../../../../assets/quêtes.ron"))
    }

    pub fn charger() -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset(CHEMIN_QUETES);
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte)
    }

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: DonneesQuetes =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("quêtes illisibles: {e}"))?;
        Ok(Self {
            quetes: donnees
                .quetes
                .into_iter()
                .map(|quete| QueteScene {
                    id: quete.id,
                    repliques_offre: quete.repliques_offre,
                    objets_requis: quete.objets_requis,
                    repliques_en_cours: quete.repliques_en_cours,
                    repliques_validation: quete.repliques_validation,
                    repliques_terminees: quete.repliques_terminees,
                })
                .collect(),
        })
    }
}

pub struct Sol {
    pub demi_dimensions: Vec3,
    pub couleur: [f32; 4],
    pub texture: Option<String>,
}

pub struct ModeleScene {
    pub chemin: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub demi_dimensions_collision: Option<Vec3>,
}

pub struct EtapeInterlocuteurScene {
    pub position: Vec3,
    pub rotation_y: f32,
    pub repliques: Vec<String>,
    pub capture: bool,
}

pub struct IndicateurQueteScene {
    pub decalage: Vec3,
    pub taille: f32,
    pub couleur: [f32; 3],
}

pub struct InterlocuteurScene {
    pub nom: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub modele: Option<String>,
    pub repliques: Vec<String>,
    pub repliques_verrouillees: Vec<String>,
    pub etapes: Vec<EtapeInterlocuteurScene>,
    pub quetes: Vec<String>,
    pub requiert_quete: Option<String>,
    pub indicateur_quete: Option<IndicateurQueteScene>,
}

pub struct AmbianceScene {
    pub ambiant: Vec3,
    pub astre_direction: Vec3,
    pub astre_couleur: Vec3,
    pub jour: bool,
}

pub struct LumiereNeonScene {
    pub portee: f32,
    pub intensite: f32,
}

pub struct DevantureScene {
    pub centre: Vec3,
    pub largeur: f32,
    pub hauteur: f32,
    pub rotation_y: f32,
    pub texture: String,
    pub couleur: [f32; 3],
    pub emissif: bool,
    pub lumiere: Option<LumiereNeonScene>,
}

pub struct SceneDonnees {
    pub joueur_modele: String,
    pub sol: Sol,
    pub boites: Vec<Boite>,
    pub pelouses: Vec<PelouseScene>,
    pub vent: VentScene,
    pub ambiance: AmbianceScene,
    pub devantures: Vec<DevantureScene>,
    pub modeles: Vec<ModeleScene>,
    pub interlocuteurs: Vec<InterlocuteurScene>,
    pub objets_quete: Vec<ObjetQueteScene>,
    pub quetes: Vec<QueteScene>,
}

impl SceneDonnees {
    pub fn embarquee() -> &'static str {
        include_str!("../../../../assets/scenes/cyberpunk.ron")
    }

    pub fn prairie_embarquee() -> &'static str {
        include_str!("../../../../assets/scenes/prairie.ron")
    }

    pub fn analyser(texte: &str, palette: &Palette) -> anyhow::Result<Self> {
        Self::analyser_avec_definitions(texte, palette, QuetesDonnees::embarquees()?)
    }

    pub fn analyser_avec_definitions(
        texte: &str,
        palette: &Palette,
        quetes: QuetesDonnees,
    ) -> anyhow::Result<Self> {
        let donnees: DonneesScene =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("scène illisible: {e}"))?;
        Ok(Self {
            sol: Sol {
                demi_dimensions: donnees.sol.demi_dimensions.into(),
                couleur: palette.rgba(&donnees.sol.couleur)?,
                texture: donnees.sol.texture.clone(),
            },
            boites: donnees
                .boites
                .iter()
                .map(|boite| Boite::depuis(boite, palette))
                .collect::<anyhow::Result<Vec<_>>>()?,
            pelouses: donnees
                .pelouses
                .iter()
                .map(|pelouse| PelouseScene::depuis(pelouse, palette))
                .collect::<anyhow::Result<Vec<_>>>()?,
            vent: VentScene {
                vitesse: donnees.vent.vitesse,
                amplitude: donnees.vent.amplitude,
            },
            ambiance: AmbianceScene {
                ambiant: palette.rgb(&donnees.ambiance.ambiant)?.into(),
                astre_direction: donnees.ambiance.astre_direction.into(),
                astre_couleur: palette.rgb(&donnees.ambiance.astre_couleur)?.into(),
                jour: donnees.ambiance.jour,
            },
            devantures: donnees
                .devantures
                .iter()
                .map(|d| {
                    Ok(DevantureScene {
                        centre: d.centre.into(),
                        largeur: d.largeur,
                        hauteur: d.hauteur,
                        rotation_y: d.rotation_y_degres.to_radians(),
                        texture: d.texture.clone(),
                        couleur: palette.rgb(&d.couleur)?,
                        emissif: d.emissif,
                        lumiere: d.lumiere.as_ref().map(|l| LumiereNeonScene {
                            portee: l.portee,
                            intensite: l.intensite,
                        }),
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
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
            joueur_modele: donnees.joueur_modele,
            interlocuteurs: donnees
                .interlocuteurs
                .iter()
                .map(|i| -> anyhow::Result<InterlocuteurScene> {
                    let indicateur_quete = i
                        .indicateur_quete
                        .as_ref()
                        .map(|indicateur| {
                            Ok::<IndicateurQueteScene, anyhow::Error>(IndicateurQueteScene {
                                decalage: indicateur.decalage.into(),
                                taille: indicateur.taille,
                                couleur: palette.rgb(&indicateur.couleur)?,
                            })
                        })
                        .transpose()?;
                    Ok(InterlocuteurScene {
                        nom: i.nom.clone(),
                        position: i.position.into(),
                        rotation_y: i.rotation_y_degres.to_radians(),
                        modele: i.modele.clone(),
                        repliques: i.repliques.clone(),
                        repliques_verrouillees: i.repliques_verrouillees.clone(),
                        etapes: i
                            .etapes
                            .iter()
                            .map(|e| EtapeInterlocuteurScene {
                                position: e.position.into(),
                                rotation_y: e.rotation_y_degres.to_radians(),
                                repliques: e.repliques.clone(),
                                capture: e.capture,
                            })
                            .collect(),
                        quetes: i.quetes.clone(),
                        requiert_quete: i.requiert_quete.clone(),
                        indicateur_quete,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            objets_quete: donnees
                .objets_quete
                .iter()
                .map(|objet| ObjetQueteScene::depuis(objet, palette))
                .collect::<anyhow::Result<Vec<_>>>()?,
            quetes: quetes.quetes,
        })
    }

    pub fn charger(palette: &Palette) -> anyhow::Result<Self> {
        Self::charger_depuis(CHEMIN_SCENE, palette)
    }

    pub fn charger_depuis(chemin_scene: &str, palette: &Palette) -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset(chemin_scene);
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser_avec_definitions(&texte, palette, QuetesDonnees::charger()?)
    }
}

impl Boite {
    fn depuis(donnees: &DonneesBoite, palette: &Palette) -> anyhow::Result<Self> {
        Ok(Self {
            centre: donnees.centre.into(),
            demi_dimensions: donnees.demi_dimensions.into(),
            couleur: palette.rgba(&donnees.couleur)?,
            texture: donnees.texture.clone(),
            collision: donnees.collision,
            visuel: donnees.visuel,
        })
    }
}

impl PelouseScene {
    fn depuis(donnees: &DonneesPelouse, palette: &Palette) -> anyhow::Result<Self> {
        if donnees.dimensions.iter().any(|dimension| *dimension <= 0.0)
            || donnees
                .taille_touffe
                .iter()
                .any(|dimension| *dimension <= 0.0)
        {
            anyhow::bail!("les dimensions d'une pelouse et de ses touffes doivent être positives");
        }
        if donnees.nombre_touffes == 0 || donnees.rayon_deformation <= 0.0 {
            anyhow::bail!("une pelouse nécessite des touffes et un rayon de déformation positifs");
        }
        Ok(Self {
            centre: donnees.centre.into(),
            dimensions: donnees.dimensions.into(),
            taille_touffe: donnees.taille_touffe.into(),
            nombre_touffes: donnees.nombre_touffes,
            couleur: palette.rgba(&donnees.couleur)?,
            rayon_deformation: donnees.rayon_deformation,
        })
    }
}

impl ObjetQueteScene {
    fn depuis(donnees: &DonneesObjetQuete, palette: &Palette) -> anyhow::Result<Self> {
        if donnees.dimensions.iter().any(|dimension| *dimension <= 0.0) {
            anyhow::bail!("les dimensions d'un objet de quête doivent être positives");
        }
        Ok(Self {
            position: donnees.position.into(),
            dimensions: donnees.dimensions.into(),
            couleur: palette.rgba(&donnees.couleur)?,
            quete: donnees.quete.clone(),
        })
    }
}

pub fn installer_scene(scene: &SceneDonnees, physique: &mut PhysicsWorld) -> Vec<RigidBodyHandle> {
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

    for boite in scene.boites_avec_collision() {
        ajouter_collider_cuboide_fixe(physique, boite.centre, boite.demi_dimensions);
    }

    for modele in &scene.modeles {
        if let Some(demi_dimensions) = modele.demi_dimensions_collision {
            ajouter_collider_cuboide_fixe(physique, modele.position, demi_dimensions);
        }
    }

    let mut corps_interlocuteurs = Vec::new();
    for interlocuteur in &scene.interlocuteurs {
        corps_interlocuteurs.push(ajouter_collider_cuboide_fixe(
            physique,
            interlocuteur.position + Vec3::Y * DEMI_HAUTEUR_PERSONNAGE,
            Vec3::new(RAYON_PERSONNAGE, DEMI_HAUTEUR_PERSONNAGE, RAYON_PERSONNAGE),
        ));
    }
    corps_interlocuteurs
}

pub fn installer_pelouses(
    scene: &SceneDonnees,
    physique: &mut PhysicsWorld,
) -> Vec<ColliderHandle> {
    scene
        .pelouses
        .iter()
        .map(|pelouse| {
            let centre = pelouse.centre + Vec3::Y * pelouse.dimensions.y * 0.5;
            let corps = physique
                .bodies
                .insert(RigidBodyBuilder::fixed().translation(centre).build());
            physique.colliders.insert_with_parent(
                ColliderBuilder::cuboid(
                    pelouse.dimensions.x * 0.5,
                    pelouse.dimensions.y * 0.5,
                    pelouse.dimensions.z * 0.5,
                )
                .sensor(true)
                .active_collision_types(ActiveCollisionTypes::all()),
                corps,
                &mut physique.bodies,
            )
        })
        .collect()
}

fn ajouter_collider_cuboide_fixe(
    physique: &mut PhysicsWorld,
    centre: Vec3,
    demi_dimensions: Vec3,
) -> RigidBodyHandle {
    let corps = physique
        .bodies
        .insert(RigidBodyBuilder::fixed().translation(centre).build());
    physique.colliders.insert_with_parent(
        ColliderBuilder::cuboid(demi_dimensions.x, demi_dimensions.y, demi_dimensions.z),
        corps,
        &mut physique.bodies,
    );
    corps
}

impl SceneDonnees {
    pub fn boites_visuelles(&self) -> impl Iterator<Item = &Boite> {
        self.boites.iter().filter(|boite| boite.visuel)
    }

    pub fn boites_avec_collision(&self) -> impl Iterator<Item = &Boite> {
        self.boites.iter().filter(|boite| boite.collision)
    }
}

#[cfg(test)]
mod tests;

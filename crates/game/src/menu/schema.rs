use anyhow::Context;
use serde::Deserialize;

use crate::palette::{CouleurRgb, CouleurRgba, Palette};

#[derive(Deserialize)]
#[serde(rename = "Menu", deny_unknown_fields)]
struct DonneesMenu {
    camera: CameraMenu,
    ambiance: DonneesAmbiance,
    #[serde(default)]
    plans: Vec<DonneesPlan>,
    #[serde(default)]
    disques: Vec<DonneesDisque>,
    #[serde(default)]
    cubes: Vec<DonneesCube>,
    #[serde(default)]
    toits: Vec<DonneesToit>,
    #[serde(default)]
    pyramides: Vec<DonneesPyramide>,
    rotor: DonneesRotor,
    dome: DonneesDome,
}

#[derive(Deserialize)]
#[serde(rename = "Camera", deny_unknown_fields)]
pub struct CameraMenu {
    pub cible: [f32; 3],
    pub distance: f32,
}

#[derive(Deserialize)]
#[serde(rename = "Ambiance", deny_unknown_fields)]
struct DonneesAmbiance {
    ambiant: CouleurRgb,
    astre_direction: [f32; 3],
    astre_couleur: CouleurRgb,
    #[serde(default)]
    jour: bool,
}

#[derive(Deserialize)]
#[serde(rename = "Plan", deny_unknown_fields)]
struct DonneesPlan {
    centre: [f32; 3],
    dimensions: [f32; 2],
    couleur: CouleurRgba,
}

#[derive(Deserialize)]
#[serde(rename = "Disque", deny_unknown_fields)]
struct DonneesDisque {
    centre: [f32; 3],
    rayon: f32,
    segments: usize,
    couleur: CouleurRgba,
}

#[derive(Deserialize)]
#[serde(rename = "Cube", deny_unknown_fields)]
struct DonneesCube {
    centre: [f32; 3],
    dimensions: [f32; 3],
    couleur: CouleurRgba,
    #[serde(default)]
    rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Toit", deny_unknown_fields)]
struct DonneesToit {
    centre: [f32; 3],
    dimensions: [f32; 3],
    couleur: CouleurRgba,
    #[serde(default)]
    rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Pyramide", deny_unknown_fields)]
struct DonneesPyramide {
    centre: [f32; 3],
    dimensions: [f32; 3],
    couleur: CouleurRgba,
    #[serde(default)]
    rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Rotor", deny_unknown_fields)]
struct DonneesRotor {
    position: [f32; 3],
    vitesse: f32,
    pales: Vec<DonneesCube>,
    moyeu: DonneesCube,
}

#[derive(Deserialize)]
#[serde(rename = "Dome", deny_unknown_fields)]
struct DonneesDome {
    centre: [f32; 3],
    rayon: f32,
    segments: usize,
    anneaux: usize,
    couleur: CouleurRgba,
    couleur_armature: CouleurRgba,
    epaisseur_armature: f32,
    longitudes: usize,
    anneaux_armatures: Vec<usize>,
}

pub struct MenuDonnees {
    pub camera: CameraMenu,
    pub ambiance: AmbianceMenu,
    pub plans: Vec<PlanMenu>,
    pub disques: Vec<DisqueMenu>,
    pub cubes: Vec<CubeMenu>,
    pub toits: Vec<ToitMenu>,
    pub pyramides: Vec<PyramideMenu>,
    pub rotor: RotorMenu,
    pub dome: DomeMenu,
}

pub struct AmbianceMenu {
    pub ambiant: [f32; 3],
    pub astre_direction: [f32; 3],
    pub astre_couleur: [f32; 3],
    pub jour: bool,
}

pub struct PlanMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 2],
    pub couleur: [f32; 4],
}

pub struct DisqueMenu {
    pub centre: [f32; 3],
    pub rayon: f32,
    pub segments: usize,
    pub couleur: [f32; 4],
}

pub struct CubeMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    pub rotation_degres: [f32; 3],
}

pub struct ToitMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    pub rotation_degres: [f32; 3],
}

pub struct PyramideMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    pub rotation_degres: [f32; 3],
}

pub struct RotorMenu {
    pub position: [f32; 3],
    pub vitesse: f32,
    pub pales: Vec<CubeMenu>,
    pub moyeu: CubeMenu,
}

pub struct DomeMenu {
    pub centre: [f32; 3],
    pub rayon: f32,
    pub segments: usize,
    pub anneaux: usize,
    pub couleur: [f32; 4],
    pub couleur_armature: [f32; 4],
    pub epaisseur_armature: f32,
    pub longitudes: usize,
    pub anneaux_armatures: Vec<usize>,
}

impl MenuDonnees {
    pub fn embarquee() -> &'static str {
        include_str!("../../../../assets/scenes/menu.ron")
    }

    pub fn analyser(texte: &str, palette: &Palette) -> anyhow::Result<Self> {
        let brut: DonneesMenu =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("menu illisible: {e}"))?;
        if brut.dome.segments == 0 || brut.dome.anneaux == 0 || brut.dome.longitudes == 0 {
            anyhow::bail!("le dôme du menu nécessite des segments, anneaux et longitudes strictement positifs");
        }
        if brut.camera.distance <= 0.0 {
            anyhow::bail!("la distance de caméra du menu doit être strictement positive");
        }

        let DonneesMenu {
            camera,
            ambiance,
            plans,
            disques,
            cubes,
            toits,
            pyramides,
            rotor,
            dome,
        } = brut;

        Ok(Self {
            camera,
            ambiance: AmbianceMenu {
                ambiant: palette.rgb(&ambiance.ambiant)?,
                astre_direction: ambiance.astre_direction,
                astre_couleur: palette.rgb(&ambiance.astre_couleur)?,
                jour: ambiance.jour,
            },
            plans: plans
                .iter()
                .map(|plan| {
                    Ok(PlanMenu {
                        centre: plan.centre,
                        dimensions: plan.dimensions,
                        couleur: palette.rgba(&plan.couleur)?,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            disques: disques
                .iter()
                .map(|disque| {
                    Ok(DisqueMenu {
                        centre: disque.centre,
                        rayon: disque.rayon,
                        segments: disque.segments,
                        couleur: palette.rgba(&disque.couleur)?,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            cubes: cubes
                .iter()
                .map(|cube| resoudre_cube(cube, palette))
                .collect::<anyhow::Result<Vec<_>>>()?,
            toits: toits
                .iter()
                .map(|toit| {
                    Ok(ToitMenu {
                        centre: toit.centre,
                        dimensions: toit.dimensions,
                        couleur: palette.rgba(&toit.couleur)?,
                        rotation_degres: toit.rotation_degres,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            pyramides: pyramides
                .iter()
                .map(|pyramide| {
                    Ok(PyramideMenu {
                        centre: pyramide.centre,
                        dimensions: pyramide.dimensions,
                        couleur: palette.rgba(&pyramide.couleur)?,
                        rotation_degres: pyramide.rotation_degres,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            rotor: RotorMenu {
                position: rotor.position,
                vitesse: rotor.vitesse,
                pales: rotor
                    .pales
                    .iter()
                    .map(|pale| resoudre_cube(pale, palette))
                    .collect::<anyhow::Result<Vec<_>>>()?,
                moyeu: resoudre_cube(&rotor.moyeu, palette)?,
            },
            dome: DomeMenu {
                centre: dome.centre,
                rayon: dome.rayon,
                segments: dome.segments,
                anneaux: dome.anneaux,
                couleur: palette.rgba(&dome.couleur)?,
                couleur_armature: palette.rgba(&dome.couleur_armature)?,
                epaisseur_armature: dome.epaisseur_armature,
                longitudes: dome.longitudes,
                anneaux_armatures: dome.anneaux_armatures,
            },
        })
    }

    pub fn charger(palette: &Palette) -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset("scenes/menu.ron");
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte, palette)
    }
}

fn resoudre_cube(donnees: &DonneesCube, palette: &Palette) -> anyhow::Result<CubeMenu> {
    Ok(CubeMenu {
        centre: donnees.centre,
        dimensions: donnees.dimensions,
        couleur: palette.rgba(&donnees.couleur)?,
        rotation_degres: donnees.rotation_degres,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_menu_embarque_est_valide() {
        let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
        let donnees = MenuDonnees::analyser(MenuDonnees::embarquee(), &palette)
            .expect("scénario de menu embarqué");
        assert!(!donnees.plans.is_empty());
        assert_eq!(donnees.rotor.pales.len(), 3);
        assert_eq!(donnees.dome.rayon, 5.5);
    }

    #[test]
    fn les_couleurs_inline_restent_acceptes() {
        let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
        let texte = MenuDonnees::embarquee().replace(
            "couleur: \"prairie_verte_sombre\"",
            "couleur: (0.20, 0.38, 0.20, 1.0)",
        );
        let donnees = MenuDonnees::analyser(&texte, &palette).expect("couleur inline dans le menu");
        assert_eq!(donnees.disques[0].couleur, [0.20, 0.38, 0.20, 1.0]);
    }
}

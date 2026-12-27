use anyhow::Context;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename = "Menu", deny_unknown_fields)]
pub struct MenuDonnees {
    pub camera: CameraMenu,
    pub ambiance: AmbianceMenu,
    #[serde(default)]
    pub plans: Vec<PlanMenu>,
    #[serde(default)]
    pub disques: Vec<DisqueMenu>,
    #[serde(default)]
    pub cubes: Vec<CubeMenu>,
    #[serde(default)]
    pub toits: Vec<ToitMenu>,
    #[serde(default)]
    pub pyramides: Vec<PyramideMenu>,
    pub rotor: RotorMenu,
    pub dome: DomeMenu,
}

#[derive(Deserialize)]
#[serde(rename = "Camera", deny_unknown_fields)]
pub struct CameraMenu {
    pub cible: [f32; 3],
    pub distance: f32,
}

#[derive(Deserialize)]
#[serde(rename = "Ambiance", deny_unknown_fields)]
pub struct AmbianceMenu {
    pub ambiant: [f32; 3],
    pub astre_direction: [f32; 3],
    pub astre_couleur: [f32; 3],
    #[serde(default)]
    pub jour: bool,
}

#[derive(Deserialize)]
#[serde(rename = "Plan", deny_unknown_fields)]
pub struct PlanMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 2],
    pub couleur: [f32; 4],
}

#[derive(Deserialize)]
#[serde(rename = "Disque", deny_unknown_fields)]
pub struct DisqueMenu {
    pub centre: [f32; 3],
    pub rayon: f32,
    pub segments: usize,
    pub couleur: [f32; 4],
}

#[derive(Deserialize)]
#[serde(rename = "Cube", deny_unknown_fields)]
pub struct CubeMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    #[serde(default)]
    pub rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Toit", deny_unknown_fields)]
pub struct ToitMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    #[serde(default)]
    pub rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Pyramide", deny_unknown_fields)]
pub struct PyramideMenu {
    pub centre: [f32; 3],
    pub dimensions: [f32; 3],
    pub couleur: [f32; 4],
    #[serde(default)]
    pub rotation_degres: [f32; 3],
}

#[derive(Deserialize)]
#[serde(rename = "Rotor", deny_unknown_fields)]
pub struct RotorMenu {
    pub position: [f32; 3],
    pub vitesse: f32,
    pub pales: Vec<CubeMenu>,
    pub moyeu: CubeMenu,
}

#[derive(Deserialize)]
#[serde(rename = "Dome", deny_unknown_fields)]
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

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: Self =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("menu illisible: {e}"))?;
        if donnees.dome.segments == 0 || donnees.dome.anneaux == 0 || donnees.dome.longitudes == 0 {
            anyhow::bail!("le dôme du menu nécessite des segments, anneaux et longitudes strictement positifs");
        }
        if donnees.camera.distance <= 0.0 {
            anyhow::bail!("la distance de caméra du menu doit être strictement positive");
        }
        Ok(donnees)
    }

    pub fn charger() -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset("scenes/menu.ron");
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_menu_embarque_est_valide() {
        let donnees =
            MenuDonnees::analyser(MenuDonnees::embarquee()).expect("scénario de menu embarqué");
        assert!(!donnees.plans.is_empty());
        assert_eq!(donnees.rotor.pales.len(), 3);
        assert_eq!(donnees.dome.rayon, 5.5);
    }
}

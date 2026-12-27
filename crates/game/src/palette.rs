use std::collections::HashMap;

use anyhow::Context;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum CouleurRgb {
    Nom(String),
    Valeurs([f32; 3]),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum CouleurRgba {
    Nom(String),
    Valeurs([f32; 4]),
}

#[derive(Deserialize)]
#[serde(rename = "Palette", deny_unknown_fields)]
struct DonneesPalette {
    couleurs: Vec<DonneesCouleur>,
}

#[derive(Deserialize)]
#[serde(rename = "Couleur", deny_unknown_fields)]
struct DonneesCouleur {
    nom: String,
    valeur: [f32; 4],
}

pub struct Palette {
    couleurs: HashMap<String, [f32; 4]>,
}

impl Palette {
    pub fn embarquee() -> &'static str {
        include_str!("../../../assets/palette.ron")
    }

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: DonneesPalette =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("palette illisible: {e}"))?;
        let mut couleurs = HashMap::new();
        for entree in donnees.couleurs {
            let nom = entree.nom;
            if couleurs.insert(nom.clone(), entree.valeur).is_some() {
                anyhow::bail!("couleur dupliquée dans la palette: {nom}");
            }
        }
        Ok(Self { couleurs })
    }

    pub fn charger() -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset("palette.ron");
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte)
    }

    pub fn rgb(&self, couleur: &CouleurRgb) -> anyhow::Result<[f32; 3]> {
        match couleur {
            CouleurRgb::Valeurs(valeurs) => Ok(*valeurs),
            CouleurRgb::Nom(nom) => {
                let valeur = self.valeur(nom)?;
                Ok([valeur[0], valeur[1], valeur[2]])
            }
        }
    }

    pub fn rgba(&self, couleur: &CouleurRgba) -> anyhow::Result<[f32; 4]> {
        match couleur {
            CouleurRgba::Valeurs(valeurs) => Ok(*valeurs),
            CouleurRgba::Nom(nom) => self.valeur(nom),
        }
    }

    fn valeur(&self, nom: &str) -> anyhow::Result<[f32; 4]> {
        self.couleurs
            .get(nom)
            .copied()
            .with_context(|| format!("couleur inconnue dans la palette: {nom}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette_de_test() -> Palette {
        Palette::analyser(Palette::embarquee()).expect("palette embarquée")
    }

    #[test]
    fn les_noms_et_les_valeurs_inline_sont_resolus() {
        let palette = palette_de_test();
        assert_eq!(
            palette
                .rgba(&CouleurRgba::Nom("invisible_transparente".to_owned()))
                .expect("couleur invisible"),
            [0.0; 4]
        );
        assert_eq!(
            palette
                .rgb(&CouleurRgb::Valeurs([0.1, 0.2, 0.3]))
                .expect("couleur inline"),
            [0.1, 0.2, 0.3]
        );
    }

    #[test]
    fn un_nom_inconnu_produit_une_erreur() {
        let palette = palette_de_test();
        assert!(palette
            .rgba(&CouleurRgba::Nom("couleur_inexistante".to_owned()))
            .is_err());
    }
}

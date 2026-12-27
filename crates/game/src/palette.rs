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
    #[serde(default)]
    roles: Vec<DonneesRole>,
}

#[derive(Deserialize)]
#[serde(rename = "Role", deny_unknown_fields)]
struct DonneesRole {
    nom: String,
    couleur: String,
}

#[derive(Deserialize)]
#[serde(rename = "Couleur", deny_unknown_fields)]
struct DonneesCouleur {
    nom: String,
    valeur: [f32; 4],
}

pub struct Palette {
    couleurs: HashMap<String, [f32; 4]>,
    roles: HashMap<String, String>,
}

impl Palette {
    pub fn embarquee() -> &'static str {
        include_str!("../../../assets/palette.ron")
    }

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: DonneesPalette =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("palette illisible: {e}"))?;
        let DonneesPalette {
            couleurs: entrees_couleurs,
            roles: entrees_roles,
        } = donnees;
        let mut couleurs = HashMap::new();
        for entree in entrees_couleurs {
            let nom = entree.nom;
            if couleurs.insert(nom.clone(), entree.valeur).is_some() {
                anyhow::bail!("couleur dupliquée dans la palette: {nom}");
            }
        }
        let mut roles = HashMap::new();
        for role in entrees_roles {
            let nom = role.nom;
            if couleurs.contains_key(&nom) || roles.contains_key(&nom) {
                anyhow::bail!("nom dupliqué dans la palette: {nom}");
            }
            if !couleurs.contains_key(&role.couleur) {
                anyhow::bail!(
                    "le role {nom} pointe vers une couleur inconnue: {}",
                    role.couleur
                );
            }
            roles.insert(nom, role.couleur);
        }
        Ok(Self { couleurs, roles })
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
        if let Some(valeur) = self.couleurs.get(nom) {
            return Ok(*valeur);
        }
        if let Some(cible) = self.roles.get(nom) {
            return self
                .couleurs
                .get(cible)
                .copied()
                .with_context(|| format!("couleur de role inconnue pour {nom}: {cible}"));
        }
        anyhow::bail!("couleur ou role inconnu dans la palette: {nom}")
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
    fn les_roles_et_les_anciens_alias_sont_resolus() {
        let palette = palette_de_test();
        let attendue = [0.2, 0.55, 0.25, 1.0];
        for nom in ["vert_clair", "feuillage_clair", "feuillage_vert_clair"] {
            assert_eq!(
                palette
                    .rgba(&CouleurRgba::Nom(nom.to_owned()))
                    .expect("couleur ou role résolu"),
                attendue
            );
        }
    }

    #[test]
    fn un_role_vers_une_couleur_inconnue_est_refuse() {
        let texte =
            Palette::embarquee().replace("couleur: \"vert_clair\"", "couleur: \"couleur_absente\"");
        assert!(Palette::analyser(&texte).is_err());
    }

    #[test]
    fn un_nom_inconnu_produit_une_erreur() {
        let palette = palette_de_test();
        assert!(palette
            .rgba(&CouleurRgba::Nom("couleur_inexistante".to_owned()))
            .is_err());
    }
}

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Monnaie {
    Kryptocoin,
    Graine,
}

impl Monnaie {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Kryptocoin => "Kryptocoin",
            Self::Graine => "égaliGraine",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Recompense {
    pub monnaie: Monnaie,
    pub quantite: u32,
}

#[derive(Default)]
pub struct GestionnaireInventaire {
    objets: BTreeMap<String, usize>,
    monnaies: BTreeMap<Monnaie, u32>,
    recompenses_creditees: BTreeSet<String>,
}

impl GestionnaireInventaire {
    pub fn nouveau() -> Self {
        Self::default()
    }

    pub fn ramasser(&mut self, quete: &str) {
        *self.objets.entry(quete.to_owned()).or_default() += 1;
    }

    pub fn crediter_recompense(&mut self, quete: &str, recompense: Recompense) -> bool {
        if !self.recompenses_creditees.insert(quete.to_owned()) {
            return false;
        }
        *self.monnaies.entry(recompense.monnaie).or_default() += recompense.quantite;
        true
    }

    pub fn objets(&self) -> Vec<(String, usize)> {
        self.objets
            .iter()
            .map(|(quete, quantite)| (quete.clone(), *quantite))
            .collect()
    }

    pub fn solde(&self, monnaie: Monnaie) -> u32 {
        self.monnaies.get(&monnaie).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_objets_sont_regroupes() {
        let mut inventaire = GestionnaireInventaire::nouveau();
        inventaire.ramasser("assistant_autonome");
        inventaire.ramasser("assistant_autonome");

        assert_eq!(
            inventaire.objets(),
            vec![("assistant_autonome".to_owned(), 2)]
        );

        let inventaire = GestionnaireInventaire::nouveau();
        assert!(inventaire.objets().is_empty());
    }

    #[test]
    fn les_recompenses_sont_distinctes_et_non_rejouables() {
        let mut inventaire = GestionnaireInventaire::nouveau();
        let kryptocoins = Recompense {
            monnaie: Monnaie::Kryptocoin,
            quantite: 100,
        };
        let graines = Recompense {
            monnaie: Monnaie::Graine,
            quantite: 100,
        };

        assert!(inventaire.crediter_recompense("poursuite_rebelle", kryptocoins));
        assert!(inventaire.crediter_recompense("assistant_autonome", graines));
        assert!(!inventaire.crediter_recompense("poursuite_rebelle", kryptocoins));

        assert_eq!(inventaire.solde(Monnaie::Kryptocoin), 100);
        assert_eq!(inventaire.solde(Monnaie::Graine), 100);
    }
}

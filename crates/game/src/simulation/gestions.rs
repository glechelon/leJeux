use std::collections::{BTreeMap, HashSet};

use anyhow::Context;
use serde::Deserialize;

use super::evenements::EvenementJeu;
use super::inventaire::Recompense;
use super::quete::Quete;

pub const CHEMIN_QUETES: &str = "quêtes.ron";

#[derive(Deserialize)]
#[serde(rename = "Quetes", deny_unknown_fields)]
struct DonneesQuetes {
    quetes: Vec<DonneesQuete>,
}

#[derive(Deserialize)]
#[serde(rename = "Quete", deny_unknown_fields)]
struct DonneesQuete {
    id: String,
    nom: String,
    type_quete: TypeQuete,
    #[serde(default)]
    recompense: Option<Recompense>,
    #[serde(default)]
    repliques_offre: Vec<String>,
    #[serde(default)]
    repliques_en_cours: Vec<String>,
    #[serde(default)]
    repliques_validation: Vec<String>,
    #[serde(default)]
    repliques_terminees: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum TypeQuete {
    Collecte { objets_requis: usize },
    Poursuite,
}

#[derive(Clone)]
pub struct QueteScene {
    pub id: String,
    pub nom: String,
    pub type_quete: TypeQuete,
    pub recompense: Option<Recompense>,
    pub repliques_offre: Vec<String>,
    pub repliques_en_cours: Vec<String>,
    pub repliques_validation: Vec<String>,
    pub repliques_terminees: Vec<String>,
}

impl QueteScene {
    pub fn objets_requis(&self) -> Option<usize> {
        match self.type_quete {
            TypeQuete::Collecte { objets_requis } => Some(objets_requis),
            TypeQuete::Poursuite => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EtatQuete {
    pub id: String,
    pub nom: String,
    pub acceptee: bool,
    pub terminee: bool,
    pub progression: Option<(usize, usize)>,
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
                    nom: quete.nom,
                    type_quete: quete.type_quete,
                    recompense: quete.recompense,
                    repliques_offre: quete.repliques_offre,
                    repliques_en_cours: quete.repliques_en_cours,
                    repliques_validation: quete.repliques_validation,
                    repliques_terminees: quete.repliques_terminees,
                })
                .collect(),
        })
    }
}

pub struct GestionnaireQuetes {
    quetes: BTreeMap<String, Quete>,
}

impl GestionnaireQuetes {
    pub fn charger() -> anyhow::Result<Self> {
        Ok(Self::nouveau(QuetesDonnees::charger()?))
    }

    pub fn embarquees() -> anyhow::Result<Self> {
        Ok(Self::nouveau(QuetesDonnees::embarquees()?))
    }

    pub fn nouveau(definitions: QuetesDonnees) -> Self {
        let quetes = definitions
            .quetes
            .into_iter()
            .map(|definition| {
                let id = definition.id.clone();
                (id, Quete::nouvelle(definition))
            })
            .collect();
        Self { quetes }
    }

    pub fn reinitialiser(&mut self) {
        for quete in self.quetes.values_mut() {
            quete.reinitialiser();
        }
    }

    pub fn accepter(&mut self, id: &str) -> Option<EvenementJeu> {
        let quete = self.quetes.get_mut(id)?;
        if quete.acceptee {
            return None;
        }
        quete.acceptee = true;
        Some(EvenementJeu::QueteAcceptee(id.to_owned()))
    }

    pub fn terminer(&mut self, id: &str) -> Option<EvenementJeu> {
        let quete = self.quetes.get_mut(id)?;
        if !quete.acceptee || quete.terminee {
            return None;
        }
        if let TypeQuete::Collecte { objets_requis } = quete.definition.type_quete {
            if quete.objets_ramasses.len() < objets_requis {
                return None;
            }
        }
        quete.terminee = true;
        Some(EvenementJeu::QueteTerminee(id.to_owned()))
    }

    pub fn ramasser(&mut self, id: &str, index: usize) -> Option<EvenementJeu> {
        let quete = self.quetes.get_mut(id)?;
        if !quete.acceptee || quete.terminee || !quete.objets_ramasses.insert(index) {
            return None;
        }
        Some(EvenementJeu::ObjetRamasse {
            quete: id.to_owned(),
            index,
        })
    }

    pub fn analyser_trace(&mut self, id_quete: &str, id_trace: &str) -> Option<EvenementJeu> {
        let quete = self.quetes.get_mut(id_quete)?;
        if !quete.acceptee || quete.terminee || !quete.traces_analysees.insert(id_trace.to_owned())
        {
            return None;
        }
        Some(EvenementJeu::TraceAnalysee {
            quete: id_quete.to_owned(),
            trace: id_trace.to_owned(),
        })
    }

    pub fn trace_analysee(&self, id_quete: &str, id_trace: &str) -> bool {
        self.quetes
            .get(id_quete)
            .is_some_and(|quete| quete.traces_analysees.contains(id_trace))
    }

    pub fn quete_acceptee(&self, id: &str) -> bool {
        self.quetes.get(id).is_some_and(|quete| quete.acceptee)
    }

    pub fn quete_terminee(&self, id: &str) -> bool {
        self.quetes.get(id).is_some_and(|quete| quete.terminee)
    }

    pub fn progression(&self, id: &str) -> Option<(usize, usize)> {
        self.quetes.get(id)?.progression()
    }

    pub fn progression_active(&self) -> Option<(usize, usize)> {
        self.quetes
            .values()
            .find(|quete| quete.acceptee && !quete.terminee && quete.progression().is_some())
            .and_then(Quete::progression)
    }

    pub fn ids_quetes_acceptees(&self) -> HashSet<String> {
        self.quetes
            .iter()
            .filter(|(_, quete)| quete.acceptee)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn definition(&self, id: &str) -> Option<&QueteScene> {
        self.quetes.get(id).map(|quete| &quete.definition)
    }

    pub fn recompense(&self, id: &str) -> Option<Recompense> {
        self.quetes.get(id)?.definition.recompense
    }

    pub fn journal(&self) -> Vec<EtatQuete> {
        self.quetes
            .values()
            .map(|quete| EtatQuete {
                id: quete.definition.id.clone(),
                nom: quete.definition.nom.clone(),
                acceptee: quete.acceptee,
                terminee: quete.terminee,
                progression: quete.progression(),
            })
            .collect()
    }

    pub fn objet_ramasse(&self, id: &str, index: usize) -> bool {
        self.quetes
            .get(id)
            .is_some_and(|quete| quete.objets_ramasses.contains(&index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_gestionnaire_suit_les_events_et_la_progression() {
        let mut gestionnaire = GestionnaireQuetes::embarquees().expect("quêtes embarquées");
        assert_eq!(
            gestionnaire.accepter("assistant_autonome"),
            Some(EvenementJeu::QueteAcceptee("assistant_autonome".to_owned()))
        );
        assert!(gestionnaire.terminer("assistant_autonome").is_none());
        assert_eq!(
            gestionnaire.ramasser("assistant_autonome", 0),
            Some(EvenementJeu::ObjetRamasse {
                quete: "assistant_autonome".to_owned(),
                index: 0,
            })
        );
        assert!(gestionnaire.ramasser("assistant_autonome", 0).is_none());
        for index in 1..10 {
            assert!(gestionnaire.ramasser("assistant_autonome", index).is_some());
        }
        assert_eq!(
            gestionnaire.progression("assistant_autonome"),
            Some((10, 10))
        );
        assert_eq!(gestionnaire.progression_active(), Some((10, 10)));
        assert_eq!(
            gestionnaire.terminer("assistant_autonome"),
            Some(EvenementJeu::QueteTerminee("assistant_autonome".to_owned()))
        );
        assert!(gestionnaire.quete_terminee("assistant_autonome"));
        assert_eq!(gestionnaire.progression_active(), None);

        gestionnaire.reinitialiser();
        assert!(!gestionnaire.quete_acceptee("assistant_autonome"));
        assert_eq!(
            gestionnaire.progression("assistant_autonome"),
            Some((0, 10))
        );
    }

    #[test]
    fn le_journal_expose_les_noms_et_les_recompenses() {
        let mut gestionnaire = GestionnaireQuetes::embarquees().expect("quêtes embarquées");
        let journal = gestionnaire.journal();
        assert_eq!(journal.len(), 2);
        assert!(journal.iter().all(|quete| !quete.acceptee));
        assert_eq!(
            gestionnaire.recompense("poursuite_rebelle"),
            Some(Recompense {
                monnaie: super::super::inventaire::Monnaie::Kryptocoin,
                quantite: 100,
            })
        );

        gestionnaire.accepter("assistant_autonome");
        let journal = gestionnaire.journal();
        let assistant = journal
            .iter()
            .find(|quete| quete.id == "assistant_autonome")
            .expect("assistant dans le journal");
        assert_eq!(assistant.nom, "Assistant autonome");
        assert!(assistant.acceptee);
        assert!(!assistant.terminee);
    }

    #[test]
    fn la_poursuite_n_a_pas_de_progression_de_collecte() {
        let gestionnaire = GestionnaireQuetes::embarquees().expect("quêtes embarquées");
        assert_eq!(gestionnaire.progression("poursuite_rebelle"), None);
    }

    #[test]
    fn les_traces_sont_enregistrees_puis_reinitialisees() {
        let mut gestionnaire = GestionnaireQuetes::embarquees().expect("quêtes embarquées");
        assert!(gestionnaire.accepter("poursuite_rebelle").is_some());
        assert_eq!(
            gestionnaire.analyser_trace("poursuite_rebelle", "trace_rebelle_1"),
            Some(EvenementJeu::TraceAnalysee {
                quete: "poursuite_rebelle".to_owned(),
                trace: "trace_rebelle_1".to_owned(),
            })
        );
        assert!(gestionnaire.trace_analysee("poursuite_rebelle", "trace_rebelle_1"));
        assert!(gestionnaire
            .analyser_trace("poursuite_rebelle", "trace_rebelle_1")
            .is_none());

        gestionnaire.reinitialiser();
        assert!(!gestionnaire.trace_analysee("poursuite_rebelle", "trace_rebelle_1"));
    }
}

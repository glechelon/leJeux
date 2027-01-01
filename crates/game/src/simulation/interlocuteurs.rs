use std::collections::BTreeMap;

use anyhow::Context;
use glam::Vec3;
use serde::Deserialize;

use super::evenements::EvenementJeu;
use super::gestions::{GestionnaireQuetes, TypeQuete};

pub const CHEMIN_INTERLOCUTEURS: &str = "interlocuteurs.ron";
pub const PORTEE_INTERACTION: f32 = 2.0;

#[derive(Deserialize)]
#[serde(rename = "Interlocuteurs", deny_unknown_fields)]
struct DonneesInterlocuteurs {
    interlocuteurs: Vec<DonneesInterlocuteurDefinition>,
}

#[derive(Deserialize)]
#[serde(rename = "InterlocuteurDefinition", deny_unknown_fields)]
struct DonneesInterlocuteurDefinition {
    id: String,
    nom: String,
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
    #[serde(default)]
    trace_requise: Option<String>,
    #[serde(default)]
    repliques_trace_requise: Vec<String>,
}

#[derive(Clone)]
pub struct EtapeInterlocuteur {
    pub position: Vec3,
    pub rotation_y: f32,
    pub repliques: Vec<String>,
    pub capture: bool,
    pub trace_requise: Option<String>,
    pub repliques_trace_requise: Vec<String>,
}

#[derive(Clone)]
pub struct InterlocuteurDefinition {
    pub id: String,
    pub nom: String,
    pub modele: Option<String>,
    pub repliques: Vec<String>,
    pub repliques_verrouillees: Vec<String>,
    pub etapes: Vec<EtapeInterlocuteur>,
    pub quetes: Vec<String>,
    pub requiert_quete: Option<String>,
}

#[derive(Clone)]
pub struct IndicateurQuete {
    pub decalage: Vec3,
    pub taille: f32,
    pub couleur: [f32; 3],
}

#[derive(Clone)]
pub struct PlacementInterlocuteur {
    pub id: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub indicateur_quete: Option<IndicateurQuete>,
}

pub struct InterlocuteursDonnees {
    pub interlocuteurs: Vec<InterlocuteurDefinition>,
}

impl InterlocuteursDonnees {
    pub fn embarquees() -> anyhow::Result<Self> {
        Self::analyser(include_str!("../../../../assets/interlocuteurs.ron"))
    }

    pub fn charger() -> anyhow::Result<Self> {
        let chemin = engine::graphique::chemin_asset(CHEMIN_INTERLOCUTEURS);
        let texte = std::fs::read_to_string(&chemin)
            .with_context(|| format!("lecture de {}", chemin.display()))?;
        Self::analyser(&texte)
    }

    pub fn analyser(texte: &str) -> anyhow::Result<Self> {
        let donnees: DonneesInterlocuteurs =
            ron::from_str(texte).map_err(|e| anyhow::anyhow!("interlocuteurs illisibles: {e}"))?;
        Ok(Self {
            interlocuteurs: donnees
                .interlocuteurs
                .into_iter()
                .map(|interlocuteur| InterlocuteurDefinition {
                    id: interlocuteur.id,
                    nom: interlocuteur.nom,
                    modele: interlocuteur.modele,
                    repliques: interlocuteur.repliques,
                    repliques_verrouillees: interlocuteur.repliques_verrouillees,
                    etapes: interlocuteur
                        .etapes
                        .into_iter()
                        .map(|etape| EtapeInterlocuteur {
                            position: etape.position.into(),
                            rotation_y: etape.rotation_y_degres.to_radians(),
                            repliques: etape.repliques,
                            capture: etape.capture,
                            trace_requise: etape.trace_requise,
                            repliques_trace_requise: etape.repliques_trace_requise,
                        })
                        .collect(),
                    quetes: interlocuteur.quetes,
                    requiert_quete: interlocuteur.requiert_quete,
                })
                .collect(),
        })
    }
}

pub struct Interlocuteur {
    definition: InterlocuteurDefinition,
    position: Vec3,
    rotation_y: f32,
    etape_courante: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeDialogue {
    Normal,
    TraceRequise,
    QueteEnCours,
    QueteAValider,
    QueteTerminee,
}

struct Dialogue {
    interlocuteur: usize,
    index: usize,
    etape: Option<usize>,
    mode: ModeDialogue,
    repliques: Vec<String>,
}

pub struct DeplacementInterlocuteur {
    pub index: usize,
    pub position: Vec3,
    pub rotation_y: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCourante {
    pub quete: String,
    pub trace: String,
}

#[derive(Default)]
pub struct ResultatInteraction {
    pub evenements: Vec<EvenementJeu>,
    pub capture: bool,
    pub fin: bool,
    pub deplacement: Option<DeplacementInterlocuteur>,
}

pub struct GestionnaireInterlocuteurs {
    definitions: BTreeMap<String, InterlocuteurDefinition>,
    interlocuteurs: Vec<Interlocuteur>,
    dialogue: Option<Dialogue>,
}

impl GestionnaireInterlocuteurs {
    pub fn charger() -> anyhow::Result<Self> {
        Self::nouveau(InterlocuteursDonnees::charger()?)
    }

    pub fn embarquees() -> anyhow::Result<Self> {
        Self::nouveau(InterlocuteursDonnees::embarquees()?)
    }

    pub fn nouveau(donnees: InterlocuteursDonnees) -> anyhow::Result<Self> {
        let mut definitions = BTreeMap::new();
        for definition in donnees.interlocuteurs {
            let id = definition.id.clone();
            if definitions.insert(id.clone(), definition).is_some() {
                anyhow::bail!("identifiant d'interlocuteur dupliqué: {id}");
            }
        }
        Ok(Self {
            definitions,
            interlocuteurs: Vec::new(),
            dialogue: None,
        })
    }

    pub fn installer_scene(&mut self, placements: &[PlacementInterlocuteur]) -> anyhow::Result<()> {
        let mut interlocuteurs = Vec::with_capacity(placements.len());
        for placement in placements {
            let definition = self
                .definitions
                .get(&placement.id)
                .cloned()
                .ok_or_else(|| {
                    anyhow::anyhow!("interlocuteur inconnu dans la scène: {}", placement.id)
                })?;
            interlocuteurs.push(Interlocuteur {
                definition,
                position: placement.position,
                rotation_y: placement.rotation_y,
                etape_courante: None,
            });
        }
        self.interlocuteurs = interlocuteurs;
        self.dialogue = None;
        Ok(())
    }

    pub fn definition(&self, id: &str) -> Option<&InterlocuteurDefinition> {
        self.definitions.get(id)
    }

    pub fn trace_courante(&self) -> Option<TraceCourante> {
        self.interlocuteurs.iter().find_map(|interlocuteur| {
            let indice = interlocuteur.etape_courante?;
            let etape = interlocuteur.definition.etapes.get(indice)?;
            let trace = etape.trace_requise.clone()?;
            let quete = interlocuteur.definition.requiert_quete.clone()?;
            Some(TraceCourante { quete, trace })
        })
    }

    fn trace_requise_non_analysee(&self, index: usize, quetes: &GestionnaireQuetes) -> bool {
        let Some(interlocuteur) = self.interlocuteurs.get(index) else {
            return false;
        };
        let Some(indice) = interlocuteur.etape_courante else {
            return false;
        };
        let Some(etape) = interlocuteur.definition.etapes.get(indice) else {
            return false;
        };
        let Some(trace) = etape.trace_requise.as_deref() else {
            return false;
        };
        let Some(quete) = interlocuteur.definition.requiert_quete.as_deref() else {
            return false;
        };
        !quetes.trace_analysee(quete, trace)
    }

    pub fn etats(&self) -> Vec<(Vec3, f32)> {
        self.interlocuteurs
            .iter()
            .filter(|interlocuteur| interlocuteur.definition.modele.is_some())
            .map(|interlocuteur| (interlocuteur.position, interlocuteur.rotation_y))
            .collect()
    }

    pub fn position(&self, nom: &str) -> Option<Vec3> {
        self.interlocuteurs
            .iter()
            .find(|interlocuteur| interlocuteur.definition.nom == nom)
            .map(|interlocuteur| interlocuteur.position)
    }

    pub fn position_donneur_quete(&self, id_quete: &str) -> Option<Vec3> {
        self.interlocuteurs
            .iter()
            .find(|interlocuteur| {
                interlocuteur
                    .definition
                    .quetes
                    .iter()
                    .any(|id| id == id_quete)
            })
            .map(|interlocuteur| interlocuteur.position)
    }

    pub fn position_cible_quete(&self, id_quete: &str) -> Option<Vec3> {
        self.interlocuteurs
            .iter()
            .find(|interlocuteur| {
                interlocuteur.definition.requiert_quete.as_deref() == Some(id_quete)
            })
            .map(|interlocuteur| interlocuteur.position)
    }

    pub fn interaction_bloquee_par_trace(
        &self,
        position_joueur: Vec3,
        quetes: &GestionnaireQuetes,
    ) -> bool {
        let Some(index) = self.indice_a_portee(position_joueur) else {
            return false;
        };
        self.trace_requise_non_analysee(index, quetes)
    }

    pub fn interactif_a_portee(&self, position_joueur: Vec3) -> Option<&str> {
        self.indice_a_portee(position_joueur)
            .map(|index| self.interlocuteurs[index].definition.nom.as_str())
    }

    pub fn fermer_dialogue_hors_portee(&mut self, position_joueur: Vec3) {
        let hors_portee = self.dialogue.as_ref().is_some_and(|dialogue| {
            self.interlocuteurs
                .get(dialogue.interlocuteur)
                .map(|interlocuteur| !Self::dans_portee(interlocuteur.position, position_joueur))
                .unwrap_or(true)
        });
        if hors_portee {
            self.dialogue = None;
        }
    }

    pub fn replique_courante(&self) -> Option<&str> {
        let dialogue = self.dialogue.as_ref()?;
        dialogue.repliques.get(dialogue.index).map(String::as_str)
    }

    pub fn interlocuteur_courant(&self) -> Option<&str> {
        let dialogue = self.dialogue.as_ref()?;
        Some(
            self.interlocuteurs
                .get(dialogue.interlocuteur)?
                .definition
                .nom
                .as_str(),
        )
    }

    pub fn interagir(
        &mut self,
        position_joueur: Vec3,
        quetes: &mut GestionnaireQuetes,
    ) -> Option<ResultatInteraction> {
        if self.dialogue.is_some() {
            return Some(self.avancer_dialogue(quetes));
        }
        let index = self.indice_a_portee(position_joueur)?;
        let etape = self.interlocuteurs[index].etape_courante;
        let mut mode = self.mode_pour(&self.interlocuteurs[index], quetes);
        if mode == ModeDialogue::Normal && self.trace_requise_non_analysee(index, quetes) {
            mode = ModeDialogue::TraceRequise;
        }
        let repliques = self.repliques_initiales(index, etape, mode, quetes);
        self.dialogue = Some(Dialogue {
            interlocuteur: index,
            index: 0,
            etape,
            mode,
            repliques,
        });
        Some(ResultatInteraction::default())
    }

    fn indice_a_portee(&self, position_joueur: Vec3) -> Option<usize> {
        self.interlocuteurs
            .iter()
            .position(|interlocuteur| Self::dans_portee(interlocuteur.position, position_joueur))
    }

    fn dans_portee(position_interlocuteur: Vec3, position_joueur: Vec3) -> bool {
        let ecart = position_joueur - position_interlocuteur;
        ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_INTERACTION * PORTEE_INTERACTION
    }

    fn mode_pour(
        &self,
        interlocuteur: &Interlocuteur,
        quetes: &GestionnaireQuetes,
    ) -> ModeDialogue {
        let Some(id) = interlocuteur.definition.quetes.first() else {
            return ModeDialogue::Normal;
        };
        let Some(definition) = quetes.definition(id) else {
            return ModeDialogue::Normal;
        };
        if !quetes.quete_acceptee(id) {
            return ModeDialogue::Normal;
        }
        let TypeQuete::Collecte { objets_requis } = definition.type_quete else {
            return ModeDialogue::Normal;
        };
        if quetes.quete_terminee(id) {
            return ModeDialogue::QueteTerminee;
        }
        let (ramasses, _) = quetes.progression(id).unwrap_or((0, objets_requis));
        if ramasses >= objets_requis {
            ModeDialogue::QueteAValider
        } else {
            ModeDialogue::QueteEnCours
        }
    }

    fn avancer_dialogue(&mut self, quetes: &mut GestionnaireQuetes) -> ResultatInteraction {
        let Some(dialogue) = self.dialogue.take() else {
            return ResultatInteraction::default();
        };
        let prochain_index = dialogue.index + 1;
        if prochain_index < dialogue.repliques.len() {
            self.dialogue = Some(Dialogue {
                index: prochain_index,
                ..dialogue
            });
            ResultatInteraction::default()
        } else {
            self.terminer_dialogue(dialogue, quetes)
        }
    }

    fn repliques_initiales(
        &self,
        index: usize,
        etape: Option<usize>,
        mode: ModeDialogue,
        quetes: &GestionnaireQuetes,
    ) -> Vec<String> {
        let Some(interlocuteur) = self.interlocuteurs.get(index) else {
            return Vec::new();
        };
        let definition = &interlocuteur.definition;
        if mode == ModeDialogue::TraceRequise {
            return etape
                .and_then(|indice| definition.etapes.get(indice))
                .map(|etape| etape.repliques_trace_requise.clone())
                .unwrap_or_default();
        }
        if mode != ModeDialogue::Normal {
            return self.repliques_de_quete(definition, mode, quetes);
        }
        if etape.is_none() && self.quete_requise_non_acceptee(definition, quetes) {
            return definition.repliques_verrouillees.clone();
        }
        if let Some(indice_etape) = etape {
            return definition
                .etapes
                .get(indice_etape)
                .map(|etape| etape.repliques.clone())
                .unwrap_or_default();
        }
        let mut repliques = definition.repliques.clone();
        if let Some(id) = definition.quetes.first() {
            if let Some(definition_quete) = quetes.definition(id) {
                if !quetes.quete_acceptee(id) {
                    repliques.extend(definition_quete.repliques_offre.clone());
                }
            }
        }
        repliques
    }

    fn repliques_de_quete(
        &self,
        definition: &InterlocuteurDefinition,
        mode: ModeDialogue,
        quetes: &GestionnaireQuetes,
    ) -> Vec<String> {
        let Some(id) = definition.quetes.first() else {
            return Vec::new();
        };
        let Some(definition_quete) = quetes.definition(id) else {
            return Vec::new();
        };
        match mode {
            ModeDialogue::TraceRequise => Vec::new(),
            ModeDialogue::QueteEnCours => definition_quete.repliques_en_cours.clone(),
            ModeDialogue::QueteAValider => definition_quete.repliques_validation.clone(),
            ModeDialogue::QueteTerminee => definition_quete.repliques_terminees.clone(),
            ModeDialogue::Normal => Vec::new(),
        }
    }

    fn quete_requise_non_acceptee(
        &self,
        definition: &InterlocuteurDefinition,
        quetes: &GestionnaireQuetes,
    ) -> bool {
        definition
            .requiert_quete
            .as_deref()
            .is_some_and(|id| !quetes.quete_acceptee(id))
    }

    fn terminer_dialogue(
        &mut self,
        dialogue: Dialogue,
        quetes: &mut GestionnaireQuetes,
    ) -> ResultatInteraction {
        let mut resultat = ResultatInteraction::default();
        if dialogue.mode != ModeDialogue::Normal {
            if dialogue.mode == ModeDialogue::QueteAValider {
                let id_quete = self
                    .interlocuteurs
                    .get(dialogue.interlocuteur)
                    .and_then(|interlocuteur| interlocuteur.definition.quetes.first().cloned());
                if let Some(id_quete) = id_quete {
                    if let Some(evenement) = quetes.terminer(&id_quete) {
                        resultat.evenements.push(evenement);
                        resultat.evenements.push(EvenementJeu::FinDemandee);
                        resultat.fin = true;
                    }
                }
            }
            return resultat;
        }

        let verrouillee = self
            .interlocuteurs
            .get(dialogue.interlocuteur)
            .map(|interlocuteur| self.quete_requise_non_acceptee(&interlocuteur.definition, quetes))
            .unwrap_or(true);
        let mut quete_a_accepter = None;
        let mut destination = None;
        if !verrouillee {
            let interlocuteur = &mut self.interlocuteurs[dialogue.interlocuteur];
            match dialogue.etape {
                None => {
                    quete_a_accepter = interlocuteur.definition.quetes.first().cloned();
                    if !interlocuteur.definition.etapes.is_empty() {
                        interlocuteur.etape_courante = Some(0);
                        let etape = &interlocuteur.definition.etapes[0];
                        destination =
                            Some((dialogue.interlocuteur, etape.position, etape.rotation_y));
                    }
                }
                Some(indice) => {
                    if let Some(etape) = interlocuteur.definition.etapes.get(indice) {
                        if etape.capture {
                            resultat.capture = true;
                        } else if let Some(prochaine_etape) =
                            interlocuteur.definition.etapes.get(indice + 1)
                        {
                            interlocuteur.etape_courante = Some(indice + 1);
                            destination = Some((
                                dialogue.interlocuteur,
                                prochaine_etape.position,
                                prochaine_etape.rotation_y,
                            ));
                        }
                    }
                }
            }
        }

        if let Some(id_quete) = quete_a_accepter {
            if let Some(evenement) = quetes.accepter(&id_quete) {
                resultat.evenements.push(evenement);
            }
        }
        if resultat.capture {
            if let Some(id_quete) = self
                .interlocuteurs
                .get(dialogue.interlocuteur)
                .and_then(|interlocuteur| interlocuteur.definition.requiert_quete.clone())
            {
                if let Some(evenement) = quetes.terminer(&id_quete) {
                    resultat.evenements.push(evenement);
                }
            }
            resultat.evenements.push(EvenementJeu::CaptureDemandee);
        }
        if let Some((index, position, rotation_y)) = destination {
            let interlocuteur = &mut self.interlocuteurs[index];
            interlocuteur.position = position;
            interlocuteur.rotation_y = rotation_y;
            resultat.deplacement = Some(DeplacementInterlocuteur {
                index,
                position,
                rotation_y,
            });
        }
        resultat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_definitions_reelles_sont_chargees() {
        let gestionnaire = GestionnaireInterlocuteurs::embarquees().expect("interlocuteurs");
        assert!(gestionnaire.definition("pnj_ruelle").is_some());
        assert!(gestionnaire.definition("pnj_prairie").is_some());
        assert!(gestionnaire.definition("rebelle_ruelle").is_some());
    }

    #[test]
    fn un_identifiant_inconnu_est_refuse() {
        let mut gestionnaire = GestionnaireInterlocuteurs::embarquees().expect("interlocuteurs");
        let placement = PlacementInterlocuteur {
            id: "inconnu".to_owned(),
            position: Vec3::ZERO,
            rotation_y: 0.0,
            indicateur_quete: None,
        };
        assert!(gestionnaire.installer_scene(&[placement]).is_err());
    }

    #[test]
    fn un_identifiant_duplique_est_refuse() {
        let donnees = InterlocuteursDonnees::analyser(
            r#"Interlocuteurs(interlocuteurs: [
                InterlocuteurDefinition(id: "pnj", nom: "PNJ", modele: None),
                InterlocuteurDefinition(id: "pnj", nom: "Autre", modele: None),
            ])"#,
        )
        .expect("données RON");
        assert!(GestionnaireInterlocuteurs::nouveau(donnees).is_err());
    }
}

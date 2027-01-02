use glam::Vec3;
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::ColliderHandle;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

use super::evenements::{EvenementJeu, FileEvenements};
use super::gestions::{GestionnaireQuetes, TypeQuete};
use super::interlocuteurs::{
    DeplacementInterlocuteur, GestionnaireInterlocuteurs, ResultatInteraction, TraceCourante,
};
use super::inventaire::GestionnaireInventaire;
use super::joueur::GestionnaireJoueur;
use super::quete::ObjectifQuete;
use super::schema;
use super::DEMI_HAUTEUR_PERSONNAGE;

pub const GRAVITE: f32 = 20.0;
const DUREE_SCAN: f32 = 3.0;
const MESSAGES_ASSISTANT: [(f32, &str); 4] = [
    (0.0, "Trace de type champ magnétique repéré."),
    (
        1.0 / 3.0,
        "Mesure de la fréquence du champ électromagnétique.",
    ),
    (
        2.0 / 3.0,
        "Visualisation de la forme du champ électromagnétique.",
    ),
    (
        1.0,
        "Détermination de la nouvelle position la plus probable.",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceScan {
    ToucheE,
    Assistant,
}

#[derive(Clone, Debug)]
pub struct ScanPoursuite {
    pub quete: String,
    pub trace: String,
    pub position_depart: Vec3,
    pub temps: f32,
    pub source: SourceScan,
}

impl ScanPoursuite {
    pub fn progression(&self) -> f32 {
        (self.temps / DUREE_SCAN).clamp(0.0, 1.0)
    }
}

pub(super) fn message_localisation_rebelle(
    position_joueur: Vec3,
    position_rebelle: Vec3,
) -> String {
    let x = position_rebelle.x.round() as i32;
    let z = position_rebelle.z.round() as i32;
    match direction_vers(position_joueur, position_rebelle) {
        "ici" => format!("Le rebelle a été trouvé aux positions ({x}, {z}), c'est ici."),
        direction => format!(
            "Le rebelle a été trouvé aux positions ({x}, {z}), c'est au {direction} de ta position."
        ),
    }
}

fn direction_vers(position_joueur: Vec3, position_rebelle: Vec3) -> &'static str {
    let ecart = position_rebelle - position_joueur;
    if ecart.z.abs() <= 0.001 && ecart.x.abs() <= 0.001 {
        return "ici";
    }
    if ecart.z < -0.001 {
        if ecart.x > 0.001 {
            return "nord-est";
        }
        if ecart.x < -0.001 {
            return "nord-ouest";
        }
        return "nord";
    }
    if ecart.z > 0.001 {
        if ecart.x > 0.001 {
            return "sud-est";
        }
        if ecart.x < -0.001 {
            return "sud-ouest";
        }
        return "sud";
    }
    if ecart.x > 0.001 {
        "est"
    } else {
        "ouest"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TraceChat {
    pub quete: String,
    pub trace: String,
    pub position: Vec3,
    pub analysee: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandeChat {
    AnalyserTrace { quete: String, trace: String },
    PoursuivreRebelle { quete: String, trace: String },
}

struct Objet {
    position: Vec3,
    quete: String,
}

struct EtatPelouse {
    collider: ColliderHandle,
    active: bool,
}

#[derive(Default, Clone, Copy)]
pub struct Entrees {
    pub avancer: bool,
    pub reculer: bool,
    pub gauche: bool,
    pub droite: bool,
    pub interagir_maintenu: bool,
}

pub struct Monde {
    physique: MondePhysique,
    gestionnaire_joueur: GestionnaireJoueur,
    corps_interlocuteurs: Vec<RigidBodyHandle>,
    pelouses: Vec<EtatPelouse>,
    gestionnaire_quetes: GestionnaireQuetes,
    gestionnaire_inventaire: GestionnaireInventaire,
    gestionnaire_interlocuteurs: GestionnaireInterlocuteurs,
    file_evenements: FileEvenements,
    objets: Vec<Objet>,
    traces_poursuite: Vec<schema::TracePoursuiteScene>,
    scan: Option<ScanPoursuite>,
    prochain_message_assistant: usize,
    scan_debloque: bool,
    message_analyse: Option<String>,
    capture_demandee: bool,
    fin_demandee: bool,
}

impl Monde {
    pub fn nouveau(scene: &schema::SceneDonnees) -> Self {
        let gestionnaire_quetes =
            GestionnaireQuetes::embarquees().expect("RON des quêtes embarquées");
        let gestionnaire_interlocuteurs =
            GestionnaireInterlocuteurs::embarquees().expect("RON des interlocuteurs embarqués");
        Self::nouveau_avec_gestionnaires(
            scene,
            gestionnaire_quetes,
            GestionnaireInventaire::nouveau(),
            gestionnaire_interlocuteurs,
        )
    }

    pub fn nouveau_avec_gestionnaire(
        scene: &schema::SceneDonnees,
        gestionnaire_quetes: GestionnaireQuetes,
    ) -> Self {
        let gestionnaire_interlocuteurs =
            GestionnaireInterlocuteurs::embarquees().expect("RON des interlocuteurs embarqués");
        Self::nouveau_avec_gestionnaires(
            scene,
            gestionnaire_quetes,
            GestionnaireInventaire::nouveau(),
            gestionnaire_interlocuteurs,
        )
    }

    pub fn nouveau_avec_gestionnaires(
        scene: &schema::SceneDonnees,
        gestionnaire_quetes: GestionnaireQuetes,
        gestionnaire_inventaire: GestionnaireInventaire,
        mut gestionnaire_interlocuteurs: GestionnaireInterlocuteurs,
    ) -> Self {
        gestionnaire_interlocuteurs
            .installer_scene(&scene.interlocuteurs)
            .expect("placements d'interlocuteurs valides");
        let mut physique = MondePhysique::new();

        let corps_interlocuteurs = schema::installer_scene(scene, &mut physique);
        let colliders_pelouses = schema::installer_pelouses(scene, &mut physique);
        let gestionnaire_joueur = GestionnaireJoueur::nouveau(
            &mut physique,
            Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0),
        );

        let objets = scene
            .objets_quete
            .iter()
            .map(|objet| Objet {
                position: objet.position,
                quete: objet.quete.clone(),
            })
            .collect::<Vec<_>>();

        Self {
            physique,
            gestionnaire_joueur,
            corps_interlocuteurs,
            pelouses: colliders_pelouses
                .into_iter()
                .map(|collider| EtatPelouse {
                    collider,
                    active: false,
                })
                .collect(),
            gestionnaire_quetes,
            gestionnaire_inventaire,
            gestionnaire_interlocuteurs,
            file_evenements: FileEvenements::default(),
            objets,
            traces_poursuite: scene.traces_poursuite.clone(),
            scan: None,
            prochain_message_assistant: 0,
            scan_debloque: false,
            message_analyse: None,
            capture_demandee: false,
            fin_demandee: false,
        }
    }

    pub fn into_gestionnaires(
        self,
    ) -> (
        GestionnaireQuetes,
        GestionnaireInventaire,
        GestionnaireInterlocuteurs,
    ) {
        (
            self.gestionnaire_quetes,
            self.gestionnaire_inventaire,
            self.gestionnaire_interlocuteurs,
        )
    }

    pub fn into_gestionnaire_quetes(self) -> GestionnaireQuetes {
        self.into_gestionnaires().0
    }

    pub fn gestionnaire_quetes(&self) -> &GestionnaireQuetes {
        &self.gestionnaire_quetes
    }

    pub fn inventaire(&self) -> &GestionnaireInventaire {
        &self.gestionnaire_inventaire
    }

    pub fn gestionnaire_interlocuteurs(&self) -> &GestionnaireInterlocuteurs {
        &self.gestionnaire_interlocuteurs
    }

    pub fn consommer_evenements(&mut self) -> Vec<EvenementJeu> {
        self.file_evenements.consommer()
    }

    fn enregistrer_evenement(&mut self, evenement: EvenementJeu) {
        match &evenement {
            EvenementJeu::ObjetRamasse { quete, .. } => {
                self.gestionnaire_inventaire.ramasser(quete);
            }
            EvenementJeu::QueteTerminee(id) => {
                if let Some(recompense) = self.gestionnaire_quetes.recompense(id) {
                    self.gestionnaire_inventaire
                        .crediter_recompense(id, recompense);
                }
            }
            _ => {}
        }
        self.file_evenements.pousser(evenement);
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        if self.capture_demandee || self.fin_demandee {
            self.gestionnaire_joueur.annuler_trajet();
            return;
        }
        self.actualiser_poursuite();
        self.avancer_scan(dt, entrees.interagir_maintenu);
        self.gestionnaire_joueur
            .deplacer(&mut self.physique, entrees, dt);
        self.physique.step();
        self.mettre_a_jour_pelouses();
        self.gestionnaire_interlocuteurs
            .fermer_dialogue_hors_portee(self.position_joueur());
    }

    pub fn position_joueur(&self) -> Vec3 {
        self.gestionnaire_joueur.position(&self.physique)
    }

    pub fn objectifs_quietes(&self) -> Vec<ObjectifQuete> {
        let mut objectifs = Vec::new();
        for etat in self.gestionnaire_quetes.journal() {
            if !etat.acceptee {
                continue;
            }
            if etat.terminee {
                if let Some(position) = self
                    .gestionnaire_interlocuteurs
                    .position_donneur_quete(&etat.id)
                {
                    objectifs.push(ObjectifQuete {
                        quete: etat.id.clone(),
                        position,
                        terminee: true,
                        cible_au_sol: false,
                        index_objet: None,
                    });
                }
                continue;
            }
            let Some(definition) = self.gestionnaire_quetes.definition(&etat.id) else {
                continue;
            };
            match definition.type_quete {
                TypeQuete::Poursuite => {
                    if self.trace_courante_active().is_some() {
                        continue;
                    }
                    if let Some(position) = self
                        .gestionnaire_interlocuteurs
                        .position_cible_quete(&etat.id)
                    {
                        objectifs.push(ObjectifQuete {
                            quete: etat.id.clone(),
                            position,
                            terminee: false,
                            cible_au_sol: false,
                            index_objet: None,
                        });
                    }
                }
                TypeQuete::Collecte { objets_requis } => {
                    let Some((ramasses, _)) = self.gestionnaire_quetes.progression(&etat.id) else {
                        continue;
                    };
                    if ramasses >= objets_requis {
                        if let Some(position) = self
                            .gestionnaire_interlocuteurs
                            .position_donneur_quete(&etat.id)
                        {
                            objectifs.push(ObjectifQuete {
                                quete: etat.id.clone(),
                                position,
                                terminee: false,
                                cible_au_sol: false,
                                index_objet: None,
                            });
                        }
                        continue;
                    }
                    for (index, objet) in self.objets.iter().enumerate() {
                        if objet.quete != etat.id
                            || self.gestionnaire_quetes.objet_ramasse(&etat.id, index)
                        {
                            continue;
                        }
                        objectifs.push(ObjectifQuete {
                            quete: etat.id.clone(),
                            position: objet.position,
                            terminee: false,
                            cible_au_sol: true,
                            index_objet: Some(index),
                        });
                    }
                }
            }
        }
        objectifs
    }

    fn mettre_a_jour_pelouses(&mut self) {
        let collider_joueur = self.gestionnaire_joueur.collider(&self.physique);
        let physique = &self.physique;
        for pelouse in &mut self.pelouses {
            pelouse.active =
                physique.intersection_pair(collider_joueur, pelouse.collider) == Some(true);
        }
    }

    pub fn pelouses_actives(&self) -> Vec<bool> {
        self.pelouses.iter().map(|pelouse| pelouse.active).collect()
    }

    pub fn orientation_joueur(&self) -> f32 {
        self.gestionnaire_joueur.orientation()
    }

    pub fn definir_orientation_joueur(&mut self, orientation: f32) {
        self.gestionnaire_joueur.definir_orientation(orientation);
    }

    pub fn joueur_au_sol(&self) -> bool {
        self.gestionnaire_joueur.au_sol()
    }

    pub fn vitesse_horizontale_joueur(&self) -> Vec3 {
        if self.capture_demandee || self.fin_demandee {
            Vec3::ZERO
        } else {
            self.gestionnaire_joueur.vitesse_horizontale()
        }
    }

    pub fn capture_demandee(&self) -> bool {
        self.capture_demandee
    }

    pub fn fin_demandee(&self) -> bool {
        self.fin_demandee
    }

    pub fn etat_objets(&self) -> Vec<bool> {
        self.objets
            .iter()
            .enumerate()
            .map(|(index, objet)| self.gestionnaire_quetes.objet_ramasse(&objet.quete, index))
            .collect()
    }

    fn trace_courante_active(&self) -> Option<(usize, TraceCourante)> {
        let courante = self.gestionnaire_interlocuteurs.trace_courante()?;
        if self
            .gestionnaire_quetes
            .trace_analysee(&courante.quete, &courante.trace)
        {
            return None;
        }
        let index = self
            .traces_poursuite
            .iter()
            .position(|trace| trace.id == courante.trace)?;
        Some((index, courante))
    }

    pub fn position_trace_active(&self) -> Option<Vec3> {
        self.trace_courante_active()
            .map(|(index, _)| self.traces_poursuite[index].position)
    }

    pub fn etats_traces(&self) -> Vec<bool> {
        let mut etats = vec![false; self.traces_poursuite.len()];
        if let Some((index, _)) = self.trace_courante_active() {
            etats[index] = true;
        }
        etats
    }

    fn trace_a_portee_active(&self) -> Option<(usize, TraceCourante)> {
        let (index, courante) = self.trace_courante_active()?;
        let position_joueur = self.position_joueur();
        let position_trace = self.traces_poursuite[index].position;
        let ecart = position_joueur - position_trace;
        (ecart.x * ecart.x + ecart.z * ecart.z
            < super::interlocuteurs::PORTEE_INTERACTION * super::interlocuteurs::PORTEE_INTERACTION)
            .then_some((index, courante))
    }

    pub fn trace_a_portee(&self) -> bool {
        self.trace_a_portee_active().is_some()
    }

    pub fn scan_disponible(&self) -> bool {
        self.scan_debloque
    }

    pub fn traces_chat(&self) -> Vec<TraceChat> {
        let quetes = self.gestionnaire_quetes.journal();
        let courante = self.gestionnaire_interlocuteurs.trace_courante();
        self.traces_poursuite
            .iter()
            .filter_map(|trace| {
                let quete = quetes
                    .iter()
                    .find(|quete| {
                        quete.acceptee
                            && self
                                .gestionnaire_quetes
                                .trace_analysee(&quete.id, &trace.id)
                    })
                    .map(|quete| quete.id.clone())
                    .or_else(|| {
                        courante
                            .as_ref()
                            .filter(|courante| courante.trace == trace.id)
                            .map(|courante| courante.quete.clone())
                    })?;
                if !self.gestionnaire_quetes.quete_acceptee(&quete) {
                    return None;
                }
                Some(TraceChat {
                    analysee: self.gestionnaire_quetes.trace_analysee(&quete, &trace.id),
                    quete,
                    trace: trace.id.clone(),
                    position: trace.position,
                })
            })
            .collect()
    }

    pub fn commande_chat_courante(&self) -> Option<CommandeChat> {
        if self.capture_demandee || self.fin_demandee || self.scan.is_some() {
            return None;
        }
        let courante = self.gestionnaire_interlocuteurs.trace_courante()?;
        if !self.gestionnaire_quetes.quete_acceptee(&courante.quete) {
            return None;
        }
        let analysee = self
            .gestionnaire_quetes
            .trace_analysee(&courante.quete, &courante.trace);
        Some(if analysee {
            CommandeChat::PoursuivreRebelle {
                quete: courante.quete,
                trace: courante.trace,
            }
        } else {
            CommandeChat::AnalyserTrace {
                quete: courante.quete,
                trace: courante.trace,
            }
        })
    }

    pub fn executer_commande_chat(&mut self, commande: &CommandeChat) -> bool {
        if self.capture_demandee || self.fin_demandee || self.scan.is_some() {
            return false;
        }
        match commande {
            CommandeChat::AnalyserTrace { quete, trace } => self.analyser_trace_chat(quete, trace),
            CommandeChat::PoursuivreRebelle { quete, trace } => {
                self.poursuivre_rebelle(quete, trace)
            }
        }
    }

    fn analyser_trace_chat(&mut self, quete: &str, trace: &str) -> bool {
        if !self
            .traces_chat()
            .iter()
            .any(|cible| !cible.analysee && cible.quete == quete && cible.trace == trace)
        {
            return false;
        }
        self.scan = Some(ScanPoursuite {
            quete: quete.to_owned(),
            trace: trace.to_owned(),
            position_depart: self.position_joueur(),
            temps: 0.0,
            source: SourceScan::Assistant,
        });
        self.prochain_message_assistant = 0;
        self.message_analyse = None;
        true
    }

    fn poursuivre_rebelle(&mut self, quete: &str, trace: &str) -> bool {
        if !self
            .traces_chat()
            .iter()
            .any(|cible| cible.analysee && cible.quete == quete && cible.trace == trace)
        {
            return false;
        }
        let Some(destination) = self.gestionnaire_interlocuteurs.position_cible_quete(quete) else {
            return false;
        };
        self.gestionnaire_joueur.definir_trajet(
            quete.to_owned(),
            Vec3::new(destination.x, DEMI_HAUTEUR_PERSONNAGE, destination.z),
        );
        true
    }

    pub fn poursuite_active(&self) -> bool {
        self.gestionnaire_joueur.trajet_actif()
    }

    fn actualiser_poursuite(&mut self) {
        let Some(quete) = self.gestionnaire_joueur.trajet_quete().map(str::to_owned) else {
            return;
        };
        let Some(destination) = self
            .gestionnaire_interlocuteurs
            .position_cible_quete(&quete)
        else {
            self.gestionnaire_joueur.annuler_trajet();
            return;
        };
        self.gestionnaire_joueur.actualiser_destination(Vec3::new(
            destination.x,
            DEMI_HAUTEUR_PERSONNAGE,
            destination.z,
        ));
    }

    pub fn scan_en_cours(&self) -> Option<&ScanPoursuite> {
        self.scan.as_ref()
    }

    pub fn message_analyse(&self) -> Option<&str> {
        self.message_analyse.as_deref()
    }

    fn demarrer_scan(&mut self, index: usize, courante: TraceCourante) {
        self.scan = Some(ScanPoursuite {
            quete: courante.quete,
            trace: self.traces_poursuite[index].id.clone(),
            position_depart: self.position_joueur(),
            temps: 0.0,
            source: SourceScan::ToucheE,
        });
        self.prochain_message_assistant = 0;
        self.message_analyse = None;
    }

    fn avancer_scan(&mut self, dt: f32, maintenu: bool) {
        let (source, temps) = {
            let Some(scan) = &self.scan else {
                return;
            };
            if scan.source == SourceScan::ToucheE && !maintenu {
                return;
            }
            (scan.source, scan.temps + dt.max(0.0))
        };
        if let Some(scan) = &mut self.scan {
            scan.temps = temps;
        }
        if source == SourceScan::Assistant {
            self.emettre_messages_intermediaires_assistant(temps);
        }
        if temps < DUREE_SCAN {
            return;
        }
        let Some(scan) = self.scan.take() else {
            return;
        };
        let Some(trace) = self
            .traces_poursuite
            .iter()
            .find(|trace| trace.id == scan.trace)
            .cloned()
        else {
            return;
        };
        if let Some(evenement) = self
            .gestionnaire_quetes
            .analyser_trace(&scan.quete, &scan.trace)
        {
            self.message_analyse = Some(trace.replique_analyse);
            self.enregistrer_evenement(evenement);
            if scan.source == SourceScan::Assistant {
                if let Some(position_rebelle) = self
                    .gestionnaire_interlocuteurs
                    .position_cible_quete(&scan.quete)
                {
                    let message =
                        message_localisation_rebelle(self.position_joueur(), position_rebelle);
                    self.message_analyse = Some(message.clone());
                    self.enregistrer_evenement(EvenementJeu::MessageAssistant(message));
                }
                self.enregistrer_evenement(EvenementJeu::ConfirmationPoursuite {
                    quete: scan.quete,
                    trace: scan.trace,
                });
            }
        }
    }

    fn emettre_messages_intermediaires_assistant(&mut self, temps: f32) {
        let progression = (temps / DUREE_SCAN).clamp(0.0, 1.0);
        while self.prochain_message_assistant < MESSAGES_ASSISTANT.len() {
            let (palier, texte) = MESSAGES_ASSISTANT[self.prochain_message_assistant];
            if progression < palier {
                break;
            }
            self.enregistrer_evenement(EvenementJeu::MessageAssistant(texte.to_owned()));
            self.prochain_message_assistant += 1;
        }
    }

    pub fn etats_interlocuteurs(&self) -> Vec<(Vec3, f32)> {
        self.gestionnaire_interlocuteurs.etats()
    }

    pub fn teleporter_joueur(&mut self, position: Vec3) {
        self.gestionnaire_joueur
            .teleporter(&mut self.physique, position);
    }

    pub fn debloquer_scan(&mut self) {
        self.scan_debloque = true;
    }

    fn indice_objet_a_portee(&self) -> Option<usize> {
        let position_joueur = self.position_joueur();
        self.objets
            .iter()
            .enumerate()
            .filter(|(index, objet)| {
                !self.gestionnaire_quetes.objet_ramasse(&objet.quete, *index)
                    && self.gestionnaire_quetes.quete_acceptee(&objet.quete)
            })
            .find(|(_, objet)| {
                let ecart = position_joueur - objet.position;
                ecart.x * ecart.x + ecart.z * ecart.z
                    < super::interlocuteurs::PORTEE_INTERACTION
                        * super::interlocuteurs::PORTEE_INTERACTION
            })
            .map(|(index, _)| index)
    }

    pub fn objet_a_portee(&self) -> bool {
        self.indice_objet_a_portee().is_some()
    }

    pub fn position_interlocuteur(&self, nom: &str) -> Option<Vec3> {
        self.gestionnaire_interlocuteurs.position(nom)
    }

    pub fn interactif_a_portee(&self) -> Option<&str> {
        let position_joueur = self.position_joueur();
        if self
            .gestionnaire_interlocuteurs
            .interaction_bloquee_par_trace(position_joueur, &self.gestionnaire_quetes)
        {
            return None;
        }
        self.gestionnaire_interlocuteurs
            .interactif_a_portee(position_joueur)
    }

    pub fn interagir(&mut self) {
        if self.capture_demandee || self.fin_demandee || self.scan.is_some() {
            return;
        }
        self.message_analyse = None;
        let position_joueur = self.position_joueur();
        if self
            .gestionnaire_interlocuteurs
            .interaction_bloquee_par_trace(position_joueur, &self.gestionnaire_quetes)
        {
            return;
        }
        if let Some(resultat) = self
            .gestionnaire_interlocuteurs
            .interagir(position_joueur, &mut self.gestionnaire_quetes)
        {
            self.appliquer_resultat_interaction(resultat);
            return;
        }
        if let Some((indice, courante)) = self.trace_a_portee_active() {
            if self.scan_debloque {
                self.demarrer_scan(indice, courante);
            }
            return;
        }
        if let Some(indice) = self.indice_objet_a_portee() {
            let id_quete = self.objets[indice].quete.clone();
            if let Some(evenement) = self.gestionnaire_quetes.ramasser(&id_quete, indice) {
                self.enregistrer_evenement(evenement);
            }
        }
    }

    fn appliquer_resultat_interaction(&mut self, resultat: ResultatInteraction) {
        let ResultatInteraction {
            evenements,
            capture,
            fin,
            deplacement,
        } = resultat;
        for evenement in evenements {
            self.enregistrer_evenement(evenement);
        }
        if capture {
            self.capture_demandee = true;
        }
        if fin {
            self.fin_demandee = true;
        }
        if let Some(deplacement) = deplacement {
            self.synchroniser_collider_interlocuteur(deplacement);
        }
    }

    fn synchroniser_collider_interlocuteur(&mut self, deplacement: DeplacementInterlocuteur) {
        if let Some(corps) = self.corps_interlocuteurs.get(deplacement.index).copied() {
            self.physique.bodies[corps].set_translation(
                deplacement.position + Vec3::Y * DEMI_HAUTEUR_PERSONNAGE,
                true,
            );
        }
    }

    pub fn replique_courante(&self) -> Option<&str> {
        self.gestionnaire_interlocuteurs.replique_courante()
    }

    pub fn interlocuteur_courant(&self) -> Option<&str> {
        self.gestionnaire_interlocuteurs.interlocuteur_courant()
    }
}

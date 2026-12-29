use std::collections::HashSet;

use glam::Vec3;
use rapier3d::control::KinematicCharacterController;
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::ColliderHandle;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

use super::evenements::{EvenementJeu, FileEvenements};
use super::gestions::{GestionnaireQuetes, TypeQuete};
use super::joueur;
use super::schema;
use super::DEMI_HAUTEUR_PERSONNAGE;

pub const GRAVITE: f32 = 20.0;
pub const PORTEE_INTERACTION: f32 = 2.0;

pub struct EtapeInterlocuteur {
    pub position: Vec3,
    pub rotation_y: f32,
    pub repliques: Vec<String>,
    pub capture: bool,
}

pub struct Interlocuteur {
    pub nom: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub repliques: Vec<String>,
    pub repliques_verrouillees: Vec<String>,
    pub etapes: Vec<EtapeInterlocuteur>,
    pub quetes: Vec<String>,
    pub requiert_quete: Option<String>,
    pub etape_courante: Option<usize>,
    a_modele: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeDialogue {
    Normal,
    QueteEnCours,
    QueteAValider,
    QueteTerminee,
}

struct Objet {
    position: Vec3,
    quete: String,
}

struct Dialogue {
    interlocuteur: usize,
    index: usize,
    etape: Option<usize>,
    mode: ModeDialogue,
    repliques: Vec<String>,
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
}

pub struct Monde {
    physique: MondePhysique,
    controleur: KinematicCharacterController,
    joueur: joueur::Joueur,
    interlocuteurs: Vec<Interlocuteur>,
    corps_interlocuteurs: Vec<RigidBodyHandle>,
    pelouses: Vec<EtatPelouse>,
    quetes: GestionnaireQuetes,
    evenements: FileEvenements,
    objets: Vec<Objet>,
    dialogue: Option<Dialogue>,
    capture_demandee: bool,
    fin_demandee: bool,
}

impl Monde {
    pub fn nouveau(scene: &schema::SceneDonnees) -> Self {
        let quetes = GestionnaireQuetes::embarquees().expect("RON des quêtes embarquées");
        Self::nouveau_avec_gestionnaire(scene, quetes)
    }

    pub fn nouveau_avec_gestionnaire(
        scene: &schema::SceneDonnees,
        quetes: GestionnaireQuetes,
    ) -> Self {
        let mut physique = MondePhysique::new();

        let corps_interlocuteurs = schema::installer_scene(scene, &mut physique);
        let colliders_pelouses = schema::installer_pelouses(scene, &mut physique);
        let joueur =
            joueur::Joueur::nouveau(&mut physique, Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0));

        let interlocuteurs = scene
            .interlocuteurs
            .iter()
            .map(|i| Interlocuteur {
                nom: i.nom.clone(),
                position: i.position,
                rotation_y: i.rotation_y,
                repliques: i.repliques.clone(),
                repliques_verrouillees: i.repliques_verrouillees.clone(),
                quetes: i.quetes.clone(),
                requiert_quete: i.requiert_quete.clone(),
                etapes: i
                    .etapes
                    .iter()
                    .map(|e| EtapeInterlocuteur {
                        position: e.position,
                        rotation_y: e.rotation_y,
                        repliques: e.repliques.clone(),
                        capture: e.capture,
                    })
                    .collect(),
                etape_courante: None,
                a_modele: i.modele.is_some(),
            })
            .collect();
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
            controleur: KinematicCharacterController::default(),
            joueur,
            interlocuteurs,
            corps_interlocuteurs,
            pelouses: colliders_pelouses
                .into_iter()
                .map(|collider| EtatPelouse {
                    collider,
                    active: false,
                })
                .collect(),
            quetes,
            evenements: FileEvenements::default(),
            objets,
            dialogue: None,
            capture_demandee: false,
            fin_demandee: false,
        }
    }

    pub fn into_gestionnaire(self) -> GestionnaireQuetes {
        self.quetes
    }

    pub fn quetes(&self) -> &GestionnaireQuetes {
        &self.quetes
    }

    pub fn vider_evenements(&mut self) -> Vec<EvenementJeu> {
        self.evenements.vider()
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        if self.capture_demandee || self.fin_demandee {
            return;
        }
        self.joueur
            .deplacer(&mut self.physique, &self.controleur, entrees, dt);
        self.physique.step();
        self.mettre_a_jour_pelouses();
        if let Some(dialogue) = &self.dialogue {
            let hors_portee = self
                .interlocuteurs
                .get(dialogue.interlocuteur)
                .map(|i| !self.dans_portee(i))
                .unwrap_or(true);
            if hors_portee {
                self.dialogue = None;
            }
        }
    }

    pub fn position_joueur(&self) -> Vec3 {
        self.joueur.position(&self.physique)
    }

    fn mettre_a_jour_pelouses(&mut self) {
        let collider_joueur = self.joueur.collider(&self.physique);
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
        self.joueur.orientation()
    }

    pub fn definir_orientation_joueur(&mut self, orientation: f32) {
        self.joueur.definir_orientation(orientation);
    }

    pub fn joueur_au_sol(&self) -> bool {
        self.joueur.au_sol()
    }

    pub fn vitesse_horizontale_joueur(&self) -> Vec3 {
        if self.capture_demandee || self.fin_demandee {
            Vec3::ZERO
        } else {
            self.joueur.vitesse_horizontale()
        }
    }

    pub fn capture_demandee(&self) -> bool {
        self.capture_demandee
    }

    pub fn fin_demandee(&self) -> bool {
        self.fin_demandee
    }

    fn objet_est_ramasse(&self, index: usize, quete: &str) -> bool {
        self.quetes.objet_ramasse(quete, index)
    }

    pub fn etat_objets(&self) -> Vec<bool> {
        self.objets
            .iter()
            .enumerate()
            .map(|(index, objet)| self.objet_est_ramasse(index, &objet.quete))
            .collect()
    }

    pub fn nombre_objets_ramasses(&self, quete: &str) -> usize {
        self.quetes
            .progression(quete)
            .map(|progression| progression.0)
            .unwrap_or(0)
    }

    pub fn progression_quete_active(&self) -> Option<(usize, usize)> {
        self.quetes.progression_active()
    }

    pub fn ids_quetes_acceptees(&self) -> HashSet<String> {
        self.quetes.ids_quetes_acceptees()
    }

    pub fn quete_acceptee(&self, id: &str) -> bool {
        self.quetes.quete_acceptee(id)
    }

    pub fn quete_terminee(&self, id: &str) -> bool {
        self.quetes.quete_terminee(id)
    }

    fn quete_requise_non_acceptee(&self, interlocuteur: &Interlocuteur) -> bool {
        interlocuteur
            .requiert_quete
            .as_deref()
            .is_some_and(|id| !self.quetes.quete_acceptee(id))
    }

    pub fn etats_interlocuteurs(&self) -> Vec<(Vec3, f32)> {
        self.interlocuteurs
            .iter()
            .filter(|i| i.a_modele)
            .map(|i| (i.position, i.rotation_y))
            .collect()
    }

    pub fn teleporter_joueur(&mut self, position: Vec3) {
        self.joueur.teleporter(&mut self.physique, position);
    }

    fn dans_portee(&self, interlocuteur: &Interlocuteur) -> bool {
        let ecart = self.position_joueur() - interlocuteur.position;
        ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_INTERACTION * PORTEE_INTERACTION
    }

    fn indice_interactif_a_portee(&self) -> Option<usize> {
        self.interlocuteurs.iter().position(|i| self.dans_portee(i))
    }

    pub fn interactif_a_portee(&self) -> Option<&str> {
        self.indice_interactif_a_portee()
            .map(|indice| self.interlocuteurs[indice].nom.as_str())
    }

    fn indice_objet_a_portee(&self) -> Option<usize> {
        let position_joueur = self.position_joueur();
        self.objets
            .iter()
            .enumerate()
            .filter(|(index, objet)| {
                !self.objet_est_ramasse(*index, &objet.quete) && self.quete_acceptee(&objet.quete)
            })
            .find(|(_, objet)| {
                let ecart = position_joueur - objet.position;
                ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_INTERACTION * PORTEE_INTERACTION
            })
            .map(|(index, _)| index)
    }

    pub fn objet_a_portee(&self) -> bool {
        self.indice_objet_a_portee().is_some()
    }

    pub fn position_interlocuteur(&self, nom: &str) -> Option<Vec3> {
        self.interlocuteurs
            .iter()
            .find(|i| i.nom == nom)
            .map(|i| i.position)
    }

    fn mode_pour(&self, interlocuteur: &Interlocuteur) -> ModeDialogue {
        let Some(id) = interlocuteur.quetes.first() else {
            return ModeDialogue::Normal;
        };
        let Some(definition) = self.quetes.definition(id) else {
            return ModeDialogue::Normal;
        };
        if !self.quetes.quete_acceptee(id) {
            return ModeDialogue::Normal;
        }
        let TypeQuete::Collecte { objets_requis } = definition.type_quete else {
            return ModeDialogue::Normal;
        };
        if self.quetes.quete_terminee(id) {
            return ModeDialogue::QueteTerminee;
        }
        let (ramasses, _) = self.quetes.progression(id).unwrap_or((0, objets_requis));
        if ramasses >= objets_requis {
            ModeDialogue::QueteAValider
        } else {
            ModeDialogue::QueteEnCours
        }
    }

    pub fn interagir(&mut self) {
        if self.capture_demandee || self.fin_demandee {
            return;
        }
        if self.dialogue.is_some() {
            self.avancer_dialogue();
        } else if let Some(indice) = self.indice_interactif_a_portee() {
            let etape = self.interlocuteurs[indice].etape_courante;
            let mode = self.mode_pour(&self.interlocuteurs[indice]);
            let repliques = self.repliques_initiales(indice, etape, mode);
            self.dialogue = Some(Dialogue {
                interlocuteur: indice,
                index: 0,
                etape,
                mode,
                repliques,
            });
        } else if let Some(indice) = self.indice_objet_a_portee() {
            let id_quete = self.objets[indice].quete.clone();
            if let Some(evenement) = self.quetes.ramasser(&id_quete, indice) {
                self.evenements.pousser(evenement);
            }
        }
    }

    fn avancer_dialogue(&mut self) {
        let Some(dialogue) = self.dialogue.take() else {
            return;
        };
        let prochain_index = dialogue.index + 1;
        if prochain_index < dialogue.repliques.len() {
            self.dialogue = Some(Dialogue {
                index: prochain_index,
                ..dialogue
            });
        } else {
            self.terminer_dialogue(dialogue);
        }
    }

    fn repliques_initiales(
        &self,
        indice: usize,
        etape: Option<usize>,
        mode: ModeDialogue,
    ) -> Vec<String> {
        let Some(interlocuteur) = self.interlocuteurs.get(indice) else {
            return Vec::new();
        };
        if mode != ModeDialogue::Normal {
            return self.repliques_de_quete(interlocuteur, mode);
        }
        if etape.is_none() && self.quete_requise_non_acceptee(interlocuteur) {
            return interlocuteur.repliques_verrouillees.clone();
        }
        if let Some(indice_etape) = etape {
            return interlocuteur
                .etapes
                .get(indice_etape)
                .map(|etape| etape.repliques.clone())
                .unwrap_or_default();
        }
        let mut repliques = interlocuteur.repliques.clone();
        if let Some(id) = interlocuteur.quetes.first() {
            if let Some(definition) = self.quetes.definition(id) {
                if !self.quetes.quete_acceptee(id) {
                    repliques.extend(definition.repliques_offre.clone());
                }
            }
        }
        repliques
    }

    fn repliques_de_quete(&self, interlocuteur: &Interlocuteur, mode: ModeDialogue) -> Vec<String> {
        let Some(id) = interlocuteur.quetes.first() else {
            return Vec::new();
        };
        let Some(definition) = self.quetes.definition(id) else {
            return Vec::new();
        };
        match mode {
            ModeDialogue::QueteEnCours => definition.repliques_en_cours.clone(),
            ModeDialogue::QueteAValider => definition.repliques_validation.clone(),
            ModeDialogue::QueteTerminee => definition.repliques_terminees.clone(),
            ModeDialogue::Normal => Vec::new(),
        }
    }

    fn terminer_dialogue(&mut self, dialogue: Dialogue) {
        if dialogue.mode != ModeDialogue::Normal {
            if dialogue.mode == ModeDialogue::QueteAValider {
                let id_quete = self
                    .interlocuteurs
                    .get(dialogue.interlocuteur)
                    .and_then(|interlocuteur| interlocuteur.quetes.first().cloned());
                if let Some(id_quete) = id_quete {
                    if let Some(evenement) = self.quetes.terminer(&id_quete) {
                        self.evenements.pousser(evenement);
                        self.evenements.pousser(EvenementJeu::FinDemandee);
                        self.fin_demandee = true;
                    }
                }
            }
            return;
        }
        let verrouillee = self
            .interlocuteurs
            .get(dialogue.interlocuteur)
            .map(|i| self.quete_requise_non_acceptee(i))
            .unwrap_or(true);
        let mut destination = None;
        let mut capture = false;
        let mut quete_a_accepter = None;
        if !verrouillee {
            let interlocuteur = &mut self.interlocuteurs[dialogue.interlocuteur];
            match dialogue.etape {
                None => {
                    quete_a_accepter = interlocuteur.quetes.first().cloned();
                    if !interlocuteur.etapes.is_empty() {
                        interlocuteur.etape_courante = Some(0);
                        let etape = &interlocuteur.etapes[0];
                        destination = Some((etape.position, etape.rotation_y));
                    }
                }
                Some(indice) => {
                    if interlocuteur.etapes[indice].capture {
                        capture = true;
                    } else if indice + 1 < interlocuteur.etapes.len() {
                        interlocuteur.etape_courante = Some(indice + 1);
                        let etape = &interlocuteur.etapes[indice + 1];
                        destination = Some((etape.position, etape.rotation_y));
                    }
                }
            }
        }

        if let Some(id_quete) = quete_a_accepter {
            if let Some(evenement) = self.quetes.accepter(&id_quete) {
                self.evenements.pousser(evenement);
            }
        }
        if capture {
            self.capture_demandee = true;
            self.evenements.pousser(EvenementJeu::CaptureDemandee);
        }
        if let Some((position, rotation_y)) = destination {
            self.deplacer_interlocuteur(dialogue.interlocuteur, position, rotation_y);
        }
    }

    fn deplacer_interlocuteur(&mut self, indice: usize, position: Vec3, rotation_y: f32) {
        {
            let interlocuteur = &mut self.interlocuteurs[indice];
            interlocuteur.position = position;
            interlocuteur.rotation_y = rotation_y;
        }
        if let Some(corps) = self.corps_interlocuteurs.get(indice).copied() {
            self.physique.bodies[corps]
                .set_translation(position + Vec3::Y * DEMI_HAUTEUR_PERSONNAGE, true);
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
                .nom
                .as_str(),
        )
    }
}

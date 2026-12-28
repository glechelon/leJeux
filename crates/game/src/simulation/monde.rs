use std::collections::HashSet;

use glam::Vec3;
use rapier3d::control::KinematicCharacterController;
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::ColliderHandle;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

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
    pub quete: Option<String>,
    pub requiert_quete: Option<String>,
    pub etape_courante: Option<usize>,
    a_modele: bool,
}

#[derive(Clone, Copy)]
struct Dialogue {
    interlocuteur: usize,
    index: usize,
    etape: Option<usize>,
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
    dialogue: Option<Dialogue>,
    capture_demandee: bool,
    ids_acceptees: HashSet<String>,
}

impl Monde {
    pub fn nouveau(scene: &schema::SceneDonnees) -> Self {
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
                quete: i.quete.clone(),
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
            dialogue: None,
            capture_demandee: false,
            ids_acceptees: HashSet::new(),
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        if self.capture_demandee {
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
        if self.capture_demandee {
            Vec3::ZERO
        } else {
            self.joueur.vitesse_horizontale()
        }
    }

    pub fn capture_demandee(&self) -> bool {
        self.capture_demandee
    }

    pub fn ids_acceptees(&self) -> &HashSet<String> {
        &self.ids_acceptees
    }

    pub fn quete_acceptee(&self, id: &str) -> bool {
        self.ids_acceptees.contains(id)
    }

    fn quete_requise_non_acceptee(&self, interlocuteur: &Interlocuteur) -> bool {
        interlocuteur
            .requiert_quete
            .as_deref()
            .is_some_and(|id| !self.ids_acceptees.contains(id))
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

    pub fn position_interlocuteur(&self, nom: &str) -> Option<Vec3> {
        self.interlocuteurs
            .iter()
            .find(|i| i.nom == nom)
            .map(|i| i.position)
    }

    pub fn interagir(&mut self) {
        if self.capture_demandee {
            return;
        }
        if self.dialogue.is_some() {
            self.avancer_dialogue();
        } else if let Some(indice) = self.indice_interactif_a_portee() {
            self.dialogue = Some(Dialogue {
                interlocuteur: indice,
                index: 0,
                etape: self.interlocuteurs[indice].etape_courante,
            });
        }
    }

    fn avancer_dialogue(&mut self) {
        let Some(dialogue) = self.dialogue.take() else {
            return;
        };
        let prochain_index = dialogue.index + 1;
        if prochain_index < self.repliques_pour(&dialogue).len() {
            self.dialogue = Some(Dialogue {
                index: prochain_index,
                ..dialogue
            });
        } else {
            self.terminer_dialogue(dialogue);
        }
    }

    fn repliques_pour<'a>(&'a self, dialogue: &Dialogue) -> &'a [String] {
        let Some(interlocuteur) = self.interlocuteurs.get(dialogue.interlocuteur) else {
            return &[];
        };
        if dialogue.etape.is_none() && self.quete_requise_non_acceptee(interlocuteur) {
            return &interlocuteur.repliques_verrouillees;
        }
        match dialogue.etape {
            Some(indice) => interlocuteur
                .etapes
                .get(indice)
                .map(|etape| etape.repliques.as_slice())
                .unwrap_or(&[]),
            None => &interlocuteur.repliques,
        }
    }

    fn terminer_dialogue(&mut self, dialogue: Dialogue) {
        let verrouillee = self
            .interlocuteurs
            .get(dialogue.interlocuteur)
            .map(|i| self.quete_requise_non_acceptee(i))
            .unwrap_or(true);
        let mut destination = None;
        let mut capture = false;
        let mut quete_acceptee = None;
        if !verrouillee {
            let interlocuteur = &mut self.interlocuteurs[dialogue.interlocuteur];
            match dialogue.etape {
                None => {
                    quete_acceptee = interlocuteur.quete.clone();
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

        if let Some(id) = quete_acceptee {
            self.ids_acceptees.insert(id);
        }
        if capture {
            self.capture_demandee = true;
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
        let dialogue = self.dialogue?;
        self.repliques_pour(&dialogue)
            .get(dialogue.index)
            .map(String::as_str)
    }

    pub fn interlocuteur_courant(&self) -> Option<&str> {
        let dialogue = self.dialogue?;
        Some(
            self.interlocuteurs
                .get(dialogue.interlocuteur)?
                .nom
                .as_str(),
        )
    }
}

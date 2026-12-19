use glam::Vec3;
use rapier3d::control::KinematicCharacterController;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

use super::joueur;
use super::schema;

pub const GRAVITE: f32 = 20.0;
pub const PORTEE_REBELLE: f32 = 1.5;
pub const PORTEE_INTERACTION: f32 = 2.0;

pub struct Interlocuteur {
    pub nom: String,
    pub position: Vec3,
    pub repliques: Vec<String>,
}

struct Dialogue {
    interlocuteur: usize,
    index: usize,
}

#[derive(Default)]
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
    mur_reference: schema::Boite,
    position_rebelle: Option<Vec3>,
    interlocuteurs: Vec<Interlocuteur>,
    dialogue: Option<Dialogue>,
    pub azimut_camera: f32,
}

impl Monde {
    pub fn nouveau(scene: &schema::SceneDonnees) -> Self {
        let mut physique = MondePhysique::new();

        schema::installer_scene(scene, &mut physique);
        let joueur =
            joueur::Joueur::nouveau(&mut physique, Vec3::new(0.0, joueur::DEMI_HAUTEUR, 0.0));

        let interlocuteurs = scene
            .interlocuteurs
            .iter()
            .map(|i| Interlocuteur {
                nom: i.nom.clone(),
                position: i.position,
                repliques: i.repliques.clone(),
            })
            .collect();
        let position_rebelle = scene
            .interlocuteurs
            .iter()
            .find(|i| i.nom == "Rebelle")
            .map(|i| i.position);

        Self {
            physique,
            controleur: KinematicCharacterController::default(),
            joueur,
            mur_reference: scene.mur_reference,
            position_rebelle,
            interlocuteurs,
            dialogue: None,
            azimut_camera: 0.0,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        self.joueur.deplacer(
            &mut self.physique,
            &self.controleur,
            entrees,
            self.azimut_camera,
            dt,
        );
        self.physique.step();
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

    pub fn joueur_au_sol(&self) -> bool {
        self.joueur.au_sol()
    }

    pub fn teleporter_joueur(&mut self, position: Vec3) {
        self.joueur.teleporter(&mut self.physique, position);
    }

    pub fn distance_joueur_mur(&self) -> f32 {
        schema::distance_mur(self.position_joueur(), &self.mur_reference)
    }

    pub fn rebelle_a_portee(&self) -> bool {
        let Some(position_rebelle) = self.position_rebelle else {
            return false;
        };
        let ecart = self.position_joueur() - position_rebelle;
        ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_REBELLE * PORTEE_REBELLE
    }

    pub fn position_rebelle(&self) -> Option<Vec3> {
        self.position_rebelle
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
        if self.dialogue.is_some() {
            self.avancer_dialogue();
        } else if let Some(indice) = self.indice_interactif_a_portee() {
            self.dialogue = Some(Dialogue {
                interlocuteur: indice,
                index: 0,
            });
        }
    }

    fn avancer_dialogue(&mut self) {
        let Some(dialogue) = &mut self.dialogue else {
            return;
        };
        dialogue.index += 1;
        let termine = self
            .interlocuteurs
            .get(dialogue.interlocuteur)
            .map(|i| dialogue.index >= i.repliques.len())
            .unwrap_or(true);
        if termine {
            self.dialogue = None;
        }
    }

    pub fn replique_courante(&self) -> Option<&str> {
        let dialogue = self.dialogue.as_ref()?;
        self.interlocuteurs
            .get(dialogue.interlocuteur)?
            .repliques
            .get(dialogue.index)
            .map(String::as_str)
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

use glam::Vec3;
use rapier3d::control::KinematicCharacterController;
use rapier3d::pipeline::PhysicsWorld as MondePhysique;

use super::personnage;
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
    personnage: personnage::Personnage,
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
        let personnage = personnage::Personnage::nouveau(
            &mut physique,
            Vec3::new(0.0, personnage::DEMI_HAUTEUR, 0.0),
        );

        let mut interlocuteurs = Vec::new();
        if let Some(pnj) = &scene.pnj {
            interlocuteurs.push(Interlocuteur {
                nom: "PNJ".to_owned(),
                position: pnj.position,
                repliques: pnj.repliques.clone(),
            });
        }
        if let Some(rebelle) = &scene.rebelle {
            interlocuteurs.push(Interlocuteur {
                nom: "Rebelle".to_owned(),
                position: rebelle.position,
                repliques: rebelle.repliques.clone(),
            });
        }

        Self {
            physique,
            controleur: KinematicCharacterController::default(),
            personnage,
            mur_reference: scene.mur_reference,
            position_rebelle: scene.rebelle.as_ref().map(|r| r.position),
            interlocuteurs,
            dialogue: None,
            azimut_camera: 0.0,
        }
    }

    pub fn mettre_a_jour(&mut self, dt: f32, entrees: &Entrees) {
        self.personnage.deplacer(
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

    pub fn position_personnage(&self) -> Vec3 {
        self.personnage.position(&self.physique)
    }

    pub fn personnage_au_sol(&self) -> bool {
        self.personnage.au_sol()
    }

    pub fn teleporter_personnage(&mut self, position: Vec3) {
        self.personnage.teleporter(&mut self.physique, position);
    }

    pub fn distance_personnage_mur(&self) -> f32 {
        schema::distance_mur(self.position_personnage(), &self.mur_reference)
    }

    pub fn rebelle_a_portee(&self) -> bool {
        let Some(position_rebelle) = self.position_rebelle else {
            return false;
        };
        let ecart = self.position_personnage() - position_rebelle;
        ecart.x * ecart.x + ecart.z * ecart.z < PORTEE_REBELLE * PORTEE_REBELLE
    }

    pub fn position_rebelle(&self) -> Option<Vec3> {
        self.position_rebelle
    }

    fn dans_portee(&self, interlocuteur: &Interlocuteur) -> bool {
        let ecart = self.position_personnage() - interlocuteur.position;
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

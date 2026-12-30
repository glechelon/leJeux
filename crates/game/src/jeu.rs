use engine::application::EntreesClavier;
use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use engine::pas_fixe::PasFixe;

use crate::menu::{Menu, MenuDonnees};
use crate::palette::Palette;
use crate::presentation;
use crate::session::SessionPartie;
use crate::simulation::evenements::EvenementJeu;
use crate::simulation::schema::{SceneDonnees, CHEMIN_PRAIRIE};
use crate::simulation::Entrees;
use crate::transition::Transition;

const DT: f32 = 1.0 / 60.0;

pub struct Jeu {
    palette: Palette,
    donnees_menu: MenuDonnees,
    mode: ModeJeu,
    transition: Transition,
    pas_fixe: PasFixe,
}

enum ModeJeu {
    Menu { menu: Option<Box<Menu>> },
    Partie { session: Option<Box<SessionPartie>> },
}

impl Jeu {
    pub fn nouveau() -> Self {
        let palette = Palette::charger().expect("chargement de la palette");
        let donnees_menu = MenuDonnees::charger(&palette).expect("chargement du menu");
        Self {
            palette,
            donnees_menu,
            mode: ModeJeu::Menu { menu: None },
            transition: Transition::nouvelle(),
            pas_fixe: PasFixe::nouveau(DT),
        }
    }

    pub fn image(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        entrees: &EntreesClavier,
        dt: f64,
    ) {
        if matches!(&self.mode, ModeJeu::Menu { .. }) {
            self.afficher_menu(contexte, camera, dt);
        } else {
            self.afficher_partie(contexte, camera, entrees, dt);
        }
    }

    fn afficher_menu(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        dt: f64,
    ) {
        let jouer_demande = {
            let ModeJeu::Menu { menu } = &mut self.mode else {
                return;
            };
            if menu.is_none() {
                let construit = Menu::nouveau(
                    &self.donnees_menu,
                    &contexte.device,
                    &contexte.queue,
                    contexte.dispositions(),
                );
                presentation::initialiser_menu(&construit, contexte, camera);
                *menu = Some(Box::new(construit));
            }
            let menu = menu.as_mut().expect("menu initialisé");
            presentation::afficher_menu(contexte, camera, menu, dt as f32)
        };

        if !jouer_demande {
            return;
        }

        self.transition = Transition::nouvelle();
        self.pas_fixe = PasFixe::nouveau(DT);
        let donnees_scene =
            SceneDonnees::charger(&self.palette).expect("chargement de la scène cyberpunk");
        let session = SessionPartie::nouvelle(donnees_scene, contexte);
        presentation::initialiser_partie(camera);
        self.mode = ModeJeu::Partie {
            session: Some(Box::new(session)),
        };
    }

    fn afficher_partie(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        entrees: &EntreesClavier,
        dt: f64,
    ) {
        let ModeJeu::Partie { session } = &mut self.mode else {
            return;
        };

        if self.transition.mettre_a_jour(dt as f32) {
            let ancienne_session = session
                .take()
                .expect("session active pendant la transition");
            let donnees_scene = SceneDonnees::charger_depuis(CHEMIN_PRAIRIE, &self.palette)
                .expect("chargement de la prairie");
            *session = Some(Box::new(SessionPartie::changer_scene(
                *ancienne_session,
                donnees_scene,
                contexte,
            )));
        }
        let session = session.as_mut().expect("session initialisée");

        if !self.transition.active() {
            let entrees_jeu = vers_entrees(entrees);
            for _ in 0..self.pas_fixe.avancer(dt as f32) {
                session.monde.mettre_a_jour(DT, &entrees_jeu);
                session.scene.mettre_a_jour_animations(
                    DT,
                    session.monde.vitesse_horizontale_joueur(),
                    session.monde.joueur_au_sol(),
                    session.monde.orientation_joueur(),
                );
                let zones_actives = session.monde.pelouses_actives();
                session.scene.mettre_a_jour_pelouses(
                    DT,
                    session.monde.position_joueur(),
                    &zones_actives,
                );
            }

            if entrees.interagir {
                session.monde.interagir();
            }
        }

        let mut fin_evenement = false;
        for evenement in session.monde.consommer_evenements() {
            match evenement {
                EvenementJeu::CaptureDemandee => self.transition.demarrer(),
                EvenementJeu::FinDemandee => fin_evenement = true,
                EvenementJeu::QueteAcceptee(_)
                | EvenementJeu::ObjetRamasse { .. }
                | EvenementJeu::QueteTerminee(_) => {}
            }
        }

        let etats_objets = session.monde.etat_objets();
        let etats_interlocuteurs = session.monde.etats_interlocuteurs();
        session.scene.synchroniser_objets(&etats_objets);
        session
            .scene
            .synchroniser_interlocuteurs(&etats_interlocuteurs);

        let retour_menu_demande = presentation::afficher_partie(
            contexte,
            camera,
            session,
            &self.transition,
            fin_evenement,
            dt as f32,
        );
        if retour_menu_demande {
            self.mode = ModeJeu::Menu { menu: None };
            self.transition = Transition::nouvelle();
            self.pas_fixe = PasFixe::nouveau(DT);
        }
    }
}

fn vers_entrees(entrees: &EntreesClavier) -> Entrees {
    Entrees {
        avancer: entrees.avancer,
        reculer: entrees.reculer,
        gauche: entrees.gauche,
        droite: entrees.droite,
    }
}

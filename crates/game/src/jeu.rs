use engine::application::{ActionApplication, EntreesClavier};
use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use engine::pas_fixe::PasFixe;

use crate::menu::{Menu, MenuDonnees};
use crate::palette::Palette;
use crate::presentation::{self, ActionMenu, ActionPartie, EtatInterfacePartie, OverlayPartie};
use crate::session::SessionPartie;
use crate::simulation::evenements::EvenementJeu;
use crate::simulation::schema::{SceneDonnees, CHEMIN_PRAIRIE};
use crate::simulation::Entrees;
use crate::transition::Transition;

const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModeJeu {
    Menu,
    Partie { pause: bool },
}

pub struct Jeu {
    palette: Palette,
    donnees_menu: MenuDonnees,
    mode: ModeJeu,
    overlay_partie: OverlayPartie,
    menu: Option<Box<Menu>>,
    session: Option<Box<SessionPartie>>,
    transition: Transition,
    pas_fixe: PasFixe,
    quitter_demande: bool,
}

impl Jeu {
    pub fn nouveau() -> Self {
        let palette = Palette::charger().expect("chargement de la palette");
        let donnees_menu = MenuDonnees::charger(&palette).expect("chargement du menu");
        Self {
            palette,
            donnees_menu,
            mode: ModeJeu::Menu,
            overlay_partie: OverlayPartie::Aucun,
            menu: None,
            session: None,
            transition: Transition::nouvelle(),
            pas_fixe: PasFixe::nouveau(DT),
            quitter_demande: false,
        }
    }

    pub fn image(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        entrees: &EntreesClavier,
        dt: f64,
    ) -> ActionApplication {
        match self.mode {
            ModeJeu::Menu => self.afficher_menu(contexte, camera, dt),
            ModeJeu::Partie { .. } => self.afficher_partie(contexte, camera, entrees, dt),
        }
        self.action_application()
    }

    fn action_application(&self) -> ActionApplication {
        if self.quitter_demande {
            ActionApplication::Quitter
        } else {
            ActionApplication::Continuer
        }
    }

    fn afficher_menu(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        dt: f64,
    ) {
        if self.menu.is_none() {
            let construit = Menu::nouveau(
                &self.donnees_menu,
                &contexte.device,
                &contexte.queue,
                contexte.dispositions(),
            );
            presentation::initialiser_menu(&construit, contexte, camera);
            self.menu = Some(Box::new(construit));
        }
        let action = {
            let menu = self.menu.as_mut().expect("menu initialisé");
            presentation::afficher_menu(contexte, camera, menu, dt as f32)
        };
        match action {
            ActionMenu::Aucune => {}
            ActionMenu::Quitter => self.demander_sortie(),
            ActionMenu::Jouer => self.demarrer_partie(contexte, camera),
        }
    }

    fn demarrer_partie(&mut self, contexte: &mut ContexteGraphique, camera: &mut CameraOrbitale) {
        self.transition = Transition::nouvelle();
        self.pas_fixe = PasFixe::nouveau(DT);
        let donnees_scene =
            SceneDonnees::charger(&self.palette).expect("chargement de la scène cyberpunk");
        let session = SessionPartie::nouvelle(donnees_scene, contexte);
        presentation::initialiser_partie(camera);
        self.session = Some(Box::new(session));
        self.menu = None;
        self.mode = ModeJeu::Partie { pause: false };
        self.overlay_partie = OverlayPartie::Aucun;
        self.quitter_demande = false;
    }

    fn afficher_partie(
        &mut self,
        contexte: &mut ContexteGraphique,
        camera: &mut CameraOrbitale,
        entrees: &EntreesClavier,
        dt: f64,
    ) {
        if entrees.echappe && !self.transition.active() {
            self.fermer_overlay_ou_basculer_pause();
        }
        let pause = match self.mode {
            ModeJeu::Partie { pause } => pause,
            ModeJeu::Menu => return,
        };

        if !pause && !self.transition.active() {
            if entrees.journal {
                self.basculer_overlay(OverlayPartie::Journal);
            } else if entrees.inventaire {
                self.basculer_overlay(OverlayPartie::Inventaire);
            }
        }
        let overlay = self.overlay_partie;
        let interface_open = overlay != OverlayPartie::Aucun;

        if !pause && !interface_open {
            self.avancer_transition(contexte, dt as f32);
        }

        let action = {
            let session = self.session.as_mut().expect("session initialisée");
            if !pause && !interface_open && !self.transition.active() {
                avancer_simulation(&mut self.pas_fixe, session, entrees, dt as f32);
            }
            let fin_evenement = if pause || interface_open {
                false
            } else {
                traiter_evenements(&mut self.transition, session)
            };
            synchroniser_scene(session);

            presentation::afficher_partie(
                contexte,
                camera,
                session,
                &self.transition,
                fin_evenement,
                EtatInterfacePartie { pause, overlay },
                dt as f32,
            )
        };
        self.appliquer_action_partie(action);
    }

    fn avancer_transition(&mut self, contexte: &mut ContexteGraphique, dt: f32) {
        if !self.transition.mettre_a_jour(dt) {
            return;
        }
        let ancienne_session = self
            .session
            .take()
            .expect("session active pendant la transition");
        let donnees_scene = SceneDonnees::charger_depuis(CHEMIN_PRAIRIE, &self.palette)
            .expect("chargement de la prairie");
        self.session = Some(Box::new(SessionPartie::changer_scene(
            *ancienne_session,
            donnees_scene,
            contexte,
        )));
    }

    fn appliquer_action_partie(&mut self, action: ActionPartie) {
        match action {
            ActionPartie::Aucune => {}
            ActionPartie::RevenirAuMenu => self.revenir_au_menu(),
            ActionPartie::Quitter => self.demander_sortie(),
        }
    }

    fn basculer_overlay(&mut self, overlay: OverlayPartie) {
        self.overlay_partie = if self.overlay_partie == overlay {
            OverlayPartie::Aucun
        } else {
            overlay
        };
        self.pas_fixe = PasFixe::nouveau(DT);
    }

    fn fermer_overlay_ou_basculer_pause(&mut self) {
        if self.overlay_partie != OverlayPartie::Aucun {
            self.overlay_partie = OverlayPartie::Aucun;
            self.pas_fixe = PasFixe::nouveau(DT);
        } else {
            self.basculer_pause();
        }
    }

    fn basculer_pause(&mut self) {
        let ModeJeu::Partie { pause } = &mut self.mode else {
            return;
        };
        *pause = !*pause;
        self.overlay_partie = OverlayPartie::Aucun;
        self.pas_fixe = PasFixe::nouveau(DT);
    }

    fn revenir_au_menu(&mut self) {
        self.session = None;
        self.menu = None;
        self.mode = ModeJeu::Menu;
        self.overlay_partie = OverlayPartie::Aucun;
        self.transition = Transition::nouvelle();
        self.pas_fixe = PasFixe::nouveau(DT);
        self.quitter_demande = false;
    }

    fn demander_sortie(&mut self) {
        self.quitter_demande = true;
    }
}

fn avancer_simulation(
    pas_fixe: &mut PasFixe,
    session: &mut SessionPartie,
    entrees: &EntreesClavier,
    dt: f32,
) {
    let entrees_jeu = vers_entrees(entrees);
    let nombre_pas = pas_fixe.avancer(dt);
    for _ in 0..nombre_pas {
        session.monde.mettre_a_jour(DT, &entrees_jeu);
        session.scene.mettre_a_jour_animations(
            DT,
            session.monde.vitesse_horizontale_joueur(),
            session.monde.joueur_au_sol(),
            session.monde.orientation_joueur(),
        );
        let zones_actives = session.monde.pelouses_actives();
        session
            .scene
            .mettre_a_jour_pelouses(DT, session.monde.position_joueur(), &zones_actives);
    }

    if entrees.interagir {
        session.monde.interagir();
    }
}

fn traiter_evenements(transition: &mut Transition, session: &mut SessionPartie) -> bool {
    let mut fin_evenement = false;
    for evenement in session.monde.consommer_evenements() {
        match evenement {
            EvenementJeu::CaptureDemandee => transition.demarrer(),
            EvenementJeu::FinDemandee => fin_evenement = true,
            EvenementJeu::QueteAcceptee(_)
            | EvenementJeu::ObjetRamasse { .. }
            | EvenementJeu::TraceAnalysee { .. }
            | EvenementJeu::QueteTerminee(_) => {}
        }
    }
    fin_evenement
}

fn synchroniser_scene(session: &mut SessionPartie) {
    let etats_objets = session.monde.etat_objets();
    let etats_traces = session.monde.etats_traces();
    let etats_interlocuteurs = session.monde.etats_interlocuteurs();
    let objectifs = session.monde.objectifs_quietes();
    let scan = session.monde.scan_en_cours().cloned();
    session.scene.synchroniser_objets(&etats_objets);
    session.scene.synchroniser_traces(&etats_traces);
    session.scene.synchroniser_scan(scan);
    session.scene.synchroniser_objectifs(objectifs);
    session
        .scene
        .synchroniser_interlocuteurs(&etats_interlocuteurs);
}

fn vers_entrees(entrees: &EntreesClavier) -> Entrees {
    Entrees {
        avancer: entrees.avancer,
        reculer: entrees.reculer,
        gauche: entrees.gauche,
        droite: entrees.droite,
        interagir_maintenu: entrees.interagir_maintenu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jeu_de_test() -> Jeu {
        let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
        let donnees_menu =
            MenuDonnees::analyser(MenuDonnees::embarquee(), &palette).expect("menu embarqué");
        Jeu {
            palette,
            donnees_menu,
            mode: ModeJeu::Menu,
            overlay_partie: OverlayPartie::Aucun,
            menu: None,
            session: None,
            transition: Transition::nouvelle(),
            pas_fixe: PasFixe::nouveau(DT),
            quitter_demande: false,
        }
    }

    #[test]
    fn echap_bascule_la_pause_uniquement_en_partie() {
        let mut jeu = jeu_de_test();
        jeu.basculer_pause();
        assert_eq!(jeu.mode, ModeJeu::Menu);

        jeu.mode = ModeJeu::Partie { pause: false };
        jeu.basculer_pause();
        assert_eq!(jeu.mode, ModeJeu::Partie { pause: true });
        jeu.basculer_pause();
        assert_eq!(jeu.mode, ModeJeu::Partie { pause: false });
    }

    #[test]
    fn retour_au_menu_reinitialise_l_etat() {
        let mut jeu = jeu_de_test();
        jeu.mode = ModeJeu::Partie { pause: true };
        jeu.transition.demarrer();

        jeu.revenir_au_menu();

        assert_eq!(jeu.mode, ModeJeu::Menu);
        assert!(!jeu.transition.active());
        assert!(jeu.session.is_none());
        assert!(jeu.menu.is_none());
        assert_eq!(jeu.overlay_partie, OverlayPartie::Aucun);
    }

    #[test]
    fn echap_ferme_d_abord_l_overlay_puis_basculer_la_pause() {
        let mut jeu = jeu_de_test();
        jeu.mode = ModeJeu::Partie { pause: false };
        jeu.basculer_overlay(OverlayPartie::Journal);
        assert_eq!(jeu.overlay_partie, OverlayPartie::Journal);

        jeu.fermer_overlay_ou_basculer_pause();
        assert_eq!(jeu.overlay_partie, OverlayPartie::Aucun);
        assert_eq!(jeu.mode, ModeJeu::Partie { pause: false });

        jeu.fermer_overlay_ou_basculer_pause();
        assert_eq!(jeu.mode, ModeJeu::Partie { pause: true });
    }

    #[test]
    fn j_et_i_basculent_les_overlays() {
        let mut jeu = jeu_de_test();
        jeu.basculer_overlay(OverlayPartie::Journal);
        assert_eq!(jeu.overlay_partie, OverlayPartie::Journal);

        jeu.basculer_overlay(OverlayPartie::Inventaire);
        assert_eq!(jeu.overlay_partie, OverlayPartie::Inventaire);

        jeu.basculer_overlay(OverlayPartie::Inventaire);
        assert_eq!(jeu.overlay_partie, OverlayPartie::Aucun);
    }

    #[test]
    fn quitter_demande_la_sortie() {
        let mut jeu = jeu_de_test();
        assert_eq!(jeu.action_application(), ActionApplication::Continuer);

        jeu.demander_sortie();

        assert_eq!(jeu.action_application(), ActionApplication::Quitter);
    }
}

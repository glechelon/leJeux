use glam::Vec3;

use engine::application::EntreesClavier;
use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use engine::pas_fixe::PasFixe;
use game::menu::{Menu, MenuDonnees};
use game::palette::Palette;
use game::scene::Scene;
use game::simulation::evenements::EvenementJeu;
use game::simulation::gestions::GestionnaireQuetes;
use game::simulation::schema::SceneDonnees;
use game::simulation::{Entrees, Monde, DEMI_HAUTEUR_PERSONNAGE};
use game::transition::Transition;

const DT: f32 = 1.0 / 60.0;

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,sctk_adwaita=off,calloop=off"),
    )
    .init();

    let mut scene: Option<Scene> = None;
    let mut monde: Option<Monde> = None;
    let mut menu: Option<Menu> = None;
    let mut menu_actif = true;
    let mut jouer_demande = false;
    let mut transition = Transition::nouvelle();
    let mut pas_fixe = PasFixe::nouveau(DT);
    let palette = Palette::charger().expect("chargement de la palette");
    let mut donnees_scene =
        SceneDonnees::charger(&palette).expect("chargement de la scène cyberpunk");
    let donnees_menu = MenuDonnees::charger(&palette).expect("chargement du menu");

    engine::application::demarrer(
        "Le Jeux — M4b4",
        CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0),
        Box::new(move |contexte, camera, entrees, dt| {
            if menu_actif {
                if menu.is_none() {
                    let construit = Menu::nouveau(
                        &donnees_menu,
                        &contexte.device,
                        &contexte.queue,
                        contexte.dispositions(),
                    );
                    contexte.definir_ambiance(construit.ambiance());
                    *camera =
                        CameraOrbitale::nouvelle(construit.cible(), construit.distance_camera());
                    menu = Some(construit);
                }
                let menu = menu.as_mut().expect("menu initialisé");
                menu.mettre_a_jour(dt as f32);
                camera.definir_cible(menu.cible());
                let maillages = menu.maillages();
                contexte.rendre(
                    camera,
                    &maillages,
                    Some(|ctx: &egui::Context| {
                        afficher_menu(ctx, &mut jouer_demande);
                    }),
                );
                if jouer_demande {
                    menu_actif = false;
                    jouer_demande = false;
                    transition = Transition::nouvelle();
                    pas_fixe = PasFixe::nouveau(DT);
                    donnees_scene =
                        SceneDonnees::charger(&palette).expect("chargement de la scène cyberpunk");
                    scene = Some(construire_scene(&donnees_scene, contexte));
                    monde = Some(Monde::nouveau_avec_gestionnaire(
                        &donnees_scene,
                        GestionnaireQuetes::charger().expect("chargement des quêtes"),
                    ));
                    *camera = CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0);
                }
                return;
            }

            if scene.is_none() {
                scene = Some(construire_scene(&donnees_scene, contexte));
            }
            if monde.is_none() {
                monde = Some(Monde::nouveau_avec_gestionnaire(
                    &donnees_scene,
                    GestionnaireQuetes::charger().expect("chargement des quêtes"),
                ));
            }

            if transition.mettre_a_jour(dt as f32) {
                let quetes = monde
                    .take()
                    .map(Monde::into_gestionnaire_quetes)
                    .expect("gestionnaire de quêtes lors du changement de scene");
                donnees_scene = SceneDonnees::charger_depuis(
                    game::simulation::schema::CHEMIN_PRAIRIE,
                    &palette,
                )
                .expect("chargement de la prairie");
                scene = Some(construire_scene(&donnees_scene, contexte));
                monde = Some(Monde::nouveau_avec_gestionnaire(&donnees_scene, quetes));
            }

            let scene_slot = &mut scene;
            let monde_slot = &mut monde;
            let scene = scene_slot.as_mut().expect("scène initialisée");
            let monde = monde_slot.as_mut().expect("monde initialisé");

            if !transition.active() {
                let entrees_jeu = vers_entrees(entrees);
                for _ in 0..pas_fixe.avancer(dt as f32) {
                    monde.mettre_a_jour(DT, &entrees_jeu);
                    scene.mettre_a_jour_animations(
                        DT,
                        monde.vitesse_horizontale_joueur(),
                        monde.joueur_au_sol(),
                        monde.orientation_joueur(),
                    );
                    let zones_actives = monde.pelouses_actives();
                    scene.mettre_a_jour_pelouses(DT, monde.position_joueur(), &zones_actives);
                }

                if entrees.interagir {
                    monde.interagir();
                }
            }
            let mut fin_evenement = false;
            for evenement in monde.consommer_evenements() {
                match evenement {
                    EvenementJeu::CaptureDemandee => transition.demarrer(),
                    EvenementJeu::FinDemandee => fin_evenement = true,
                    EvenementJeu::QueteAcceptee(_)
                    | EvenementJeu::ObjetRamasse { .. }
                    | EvenementJeu::QueteTerminee(_) => {}
                }
            }
            scene.synchroniser_objets(&monde.etat_objets());
            scene.synchroniser_interlocuteurs(&monde.etats_interlocuteurs());

            camera.definir_cible(
                monde.position_joueur() + Vec3::Y * (DEMI_HAUTEUR_PERSONNAGE * 0.75),
            );
            camera.suivre_azimut(monde.orientation_joueur() + std::f32::consts::PI, dt as f32);
            definir_bornes_camera(camera, &donnees_scene);

            let (nom_interactif, replique, nom_courant) = if transition.active() {
                (None, None, None)
            } else {
                (
                    monde.interactif_a_portee().map(str::to_owned),
                    monde.replique_courante().map(str::to_owned),
                    monde.interlocuteur_courant().map(str::to_owned),
                )
            };
            let fin = monde.fin_demandee() || fin_evenement;
            let invite = if fin {
                None
            } else {
                nom_interactif.filter(|_| replique.is_none())
            };
            let objet_a_portee = !transition.active()
                && !fin
                && invite.is_none()
                && replique.is_none()
                && monde.objet_a_portee();
            let progression = monde.gestionnaire_quetes().progression_active();
            let capture = monde.capture_demandee();
            let opacite = transition.opacite();
            let mut retour_menu_demande = false;
            let quetes_acceptees = monde.gestionnaire_quetes().ids_quetes_acceptees();

            contexte.rendre(
                camera,
                &scene.maillages(monde.position_joueur(), &quetes_acceptees),
                Some(|ctx: &egui::Context| {
                    if let Some(nom) = &invite {
                        egui::Area::new(egui::Id::new("invite_interactif"))
                            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
                            .show(ctx, |ui| {
                                cadre_texte(
                                    ui,
                                    &format!("E : parler au {nom}"),
                                    couleur_pour_nom(nom),
                                );
                            });
                    }
                    if objet_a_portee {
                        egui::Area::new(egui::Id::new("invite_objet"))
                            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
                            .show(ctx, |ui| {
                                cadre_texte(
                                    ui,
                                    "E : ramasser un composant",
                                    egui::Color32::from_rgb(0x8f, 0xd8, 0x9a),
                                );
                            });
                    }
                    if let Some((ramasses, requis)) = progression {
                        egui::Area::new(egui::Id::new("progression_quete"))
                            .anchor(egui::Align2::LEFT_TOP, [12.0, 12.0])
                            .show(ctx, |ui| {
                                cadre_texte(
                                    ui,
                                    &format!("Composants : {ramasses}/{requis}"),
                                    egui::Color32::from_rgb(0x8f, 0xd8, 0x9a),
                                );
                            });
                    }
                    if let (Some(nom), Some(texte)) = (&nom_courant, &replique) {
                        egui::Area::new(egui::Id::new("dialogue"))
                            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0])
                            .show(ctx, |ui| {
                                egui::Frame::NONE
                                    .fill(egui::Color32::from_black_alpha(190))
                                    .stroke(egui::Stroke::new(1.5_f32, couleur_pour_nom(nom)))
                                    .corner_radius(8.0)
                                    .inner_margin(14.0)
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(nom)
                                                .color(couleur_pour_nom(nom))
                                                .strong(),
                                        );
                                        ui.label(
                                            egui::RichText::new(texte)
                                                .color(egui::Color32::WHITE)
                                                .size(20.0),
                                        );
                                        ui.label(
                                            egui::RichText::new("E : continuer")
                                                .color(egui::Color32::LIGHT_GRAY)
                                                .small(),
                                        );
                                    });
                            });
                    }
                    if capture {
                        afficher_capture(ctx);
                    }
                    if fin {
                        afficher_fin(ctx, &mut retour_menu_demande);
                    }
                    if opacite > 0.0 {
                        afficher_fondu(ctx, opacite);
                    }
                }),
            );
            if retour_menu_demande {
                menu_actif = true;
                menu = None;
                *scene_slot = None;
                *monde_slot = None;
                jouer_demande = false;
                transition = Transition::nouvelle();
                pas_fixe = PasFixe::nouveau(DT);
            }
        }),
    )
    .expect("boucle d'application");
}

fn construire_scene(donnees: &SceneDonnees, contexte: &mut ContexteGraphique) -> Scene {
    let construite = Scene::construire(
        donnees,
        &contexte.device,
        &contexte.queue,
        contexte.dispositions(),
    )
    .expect("construction de la scène");
    contexte.definir_ambiance(construite.ambiance());
    construite
}

fn definir_bornes_camera(camera: &mut CameraOrbitale, donnees: &SceneDonnees) {
    let demi_dimensions = donnees.sol.demi_dimensions;
    let marge = 0.5;
    camera.definir_bornes(
        Vec3::new(-demi_dimensions.x + marge, 0.3, -demi_dimensions.z + marge),
        Vec3::new(
            demi_dimensions.x - marge,
            f32::INFINITY,
            demi_dimensions.z - marge,
        ),
    );
}

fn vers_entrees(entrees: &EntreesClavier) -> Entrees {
    Entrees {
        avancer: entrees.avancer,
        reculer: entrees.reculer,
        gauche: entrees.gauche,
        droite: entrees.droite,
    }
}

const COULEUR_PNJ_UI: egui::Color32 = egui::Color32::from_rgb(0x4d, 0xc8, 0xd8);
const COULEUR_REBELLE_UI: egui::Color32 = egui::Color32::from_rgb(0xe8, 0x8a, 0x5a);

fn couleur_pour_nom(nom: &str) -> egui::Color32 {
    if nom == "PNJ" {
        COULEUR_PNJ_UI
    } else {
        COULEUR_REBELLE_UI
    }
}

fn afficher_menu(ctx: &egui::Context, jouer_demande: &mut bool) {
    egui::Area::new(egui::Id::new("menu_principal"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("LE JEUX")
                        .color(egui::Color32::WHITE)
                        .strong()
                        .size(34.0),
                );
                ui.label(
                    egui::RichText::new("Une démo cyberpunk → solarpunk")
                        .color(egui::Color32::LIGHT_GRAY)
                        .size(16.0),
                );
                ui.add_space(18.0);
                let bouton = ui.add_sized(
                    [190.0, 52.0],
                    egui::Button::new(
                        egui::RichText::new("Jouer")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(24.0),
                    )
                    .fill(egui::Color32::from_rgb(0x24, 0x65, 0x46))
                    .stroke(egui::Stroke::new(
                        2.0_f32,
                        egui::Color32::from_rgb(0x8f, 0xd8, 0x9a),
                    ))
                    .corner_radius(10.0),
                );
                if bouton.clicked() {
                    *jouer_demande = true;
                }
            });
        });
}

fn afficher_fin(ctx: &egui::Context, retour_menu: &mut bool) {
    egui::Area::new(egui::Id::new("fin_demande"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(egui::Color32::from_black_alpha(220))
                .stroke(egui::Stroke::new(
                    2.0_f32,
                    egui::Color32::from_rgb(0x8f, 0xd8, 0x9a),
                ))
                .corner_radius(10.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Démo terminée")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(32.0),
                    );
                    ui.label(
                        egui::RichText::new("L'assistant autonome basique est reconstitué !")
                            .color(egui::Color32::LIGHT_GRAY)
                            .size(18.0),
                    );
                    ui.add_space(12.0);
                    if ui.button("Retour au menu").clicked() {
                        *retour_menu = true;
                    }
                });
        });
}

fn afficher_capture(ctx: &egui::Context) {
    egui::Area::new(egui::Id::new("capture"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new("Tu es capturé !")
                    .color(egui::Color32::WHITE)
                    .strong()
                    .size(32.0),
            );
        });
}

fn afficher_fondu(ctx: &egui::Context, opacite: f32) {
    let alpha = (opacite.clamp(0.0, 1.0) * 255.0).round() as u8;
    egui::Area::new(egui::Id::new("fondu_transition"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let ecran = ctx.content_rect();
            let _ = ui.allocate_exact_size(ecran.size(), egui::Sense::hover());
            ui.painter()
                .rect_filled(ecran, 0.0, egui::Color32::from_black_alpha(alpha));
        });
}

fn cadre_texte(ui: &mut egui::Ui, texte: &str, couleur: egui::Color32) {
    egui::Frame::NONE
        .fill(egui::Color32::from_black_alpha(160))
        .stroke(egui::Stroke::new(1.0_f32, couleur))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(texte)
                    .color(egui::Color32::WHITE)
                    .strong(),
            );
        });
}

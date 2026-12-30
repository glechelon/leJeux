use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use glam::Vec3;

use crate::menu::Menu;
use crate::session::SessionPartie;
use crate::simulation::schema::SceneDonnees;
use crate::simulation::DEMI_HAUTEUR_PERSONNAGE;
use crate::transition::Transition;

const COULEUR_PNJ_UI: egui::Color32 = egui::Color32::from_rgb(0x4d, 0xc8, 0xd8);
const COULEUR_REBELLE_UI: egui::Color32 = egui::Color32::from_rgb(0xe8, 0x8a, 0x5a);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionMenu {
    Aucune,
    Jouer,
    Quitter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionPartie {
    Aucune,
    RevenirAuMenu,
    Quitter,
}

struct VuePartie {
    invite: Option<String>,
    trace_a_portee: bool,
    scan_en_cours: bool,
    message_analyse: Option<String>,
    objet_a_portee: bool,
    progression: Option<(usize, usize)>,
    nom_courant: Option<String>,
    replique: Option<String>,
    capture: bool,
    fin: bool,
    pause: bool,
    opacite: f32,
}

pub fn initialiser_menu(
    menu: &Menu,
    contexte: &mut ContexteGraphique,
    camera: &mut CameraOrbitale,
) {
    contexte.definir_ambiance(menu.ambiance());
    *camera = CameraOrbitale::nouvelle(menu.cible(), menu.distance_camera());
}

pub fn initialiser_partie(camera: &mut CameraOrbitale) {
    *camera = CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0);
}

pub fn afficher_menu(
    contexte: &mut ContexteGraphique,
    camera: &mut CameraOrbitale,
    menu: &mut Menu,
    dt: f32,
) -> ActionMenu {
    menu.mettre_a_jour(dt);
    camera.definir_cible(menu.cible());
    let maillages = menu.maillages();
    let mut action = ActionMenu::Aucune;
    contexte.presenter(
        camera,
        &maillages,
        Some(|ctx: &egui::Context| {
            action = afficher_ecran_menu(ctx);
        }),
    );
    action
}

pub fn afficher_partie(
    contexte: &mut ContexteGraphique,
    camera: &mut CameraOrbitale,
    session: &SessionPartie,
    transition: &Transition,
    fin_evenement: bool,
    pause: bool,
    dt: f32,
) -> ActionPartie {
    let monde = &session.monde;
    camera.definir_cible(monde.position_joueur() + Vec3::Y * (DEMI_HAUTEUR_PERSONNAGE * 0.75));
    camera.suivre_azimut(monde.orientation_joueur() + std::f32::consts::PI, dt);
    definir_bornes_camera(camera, &session.donnees);

    let (nom_interactif, replique, nom_courant) = if transition.active() || pause {
        (None, None, None)
    } else {
        (
            monde.interactif_a_portee().map(str::to_owned),
            monde.replique_courante().map(str::to_owned),
            monde.interlocuteur_courant().map(str::to_owned),
        )
    };
    let fin = monde.fin_demandee() || fin_evenement;
    let invite = if fin || pause {
        None
    } else {
        nom_interactif.filter(|_| replique.is_none())
    };
    let trace_a_portee = !transition.active()
        && !fin
        && !pause
        && invite.is_none()
        && replique.is_none()
        && monde.trace_a_portee();
    let scan_en_cours = !transition.active() && !pause && monde.scan_en_cours().is_some();
    let objet_a_portee = !transition.active()
        && !fin
        && !pause
        && invite.is_none()
        && replique.is_none()
        && !trace_a_portee
        && !scan_en_cours
        && monde.objet_a_portee();
    let message_analyse = if transition.active() || pause {
        None
    } else {
        monde.message_analyse().map(str::to_owned)
    };
    let progression = monde.gestionnaire_quetes().progression_active();
    let capture = monde.capture_demandee();
    let opacite = transition.opacite();
    let mut action = ActionPartie::Aucune;
    let quetes_acceptees = monde.gestionnaire_quetes().ids_quetes_acceptees();
    let maillages = session
        .scene
        .maillages(monde.position_joueur(), &quetes_acceptees);
    let vue = VuePartie {
        invite,
        trace_a_portee,
        scan_en_cours,
        message_analyse,
        objet_a_portee,
        progression,
        nom_courant,
        replique,
        capture,
        fin,
        pause,
        opacite,
    };

    contexte.presenter(
        camera,
        &maillages,
        Some(|ctx: &egui::Context| {
            afficher_interface_partie(ctx, &vue, &mut action);
        }),
    );
    action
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

fn couleur_pour_nom(nom: &str) -> egui::Color32 {
    if nom == "PNJ" {
        COULEUR_PNJ_UI
    } else {
        COULEUR_REBELLE_UI
    }
}

fn afficher_interface_partie(ctx: &egui::Context, vue: &VuePartie, action: &mut ActionPartie) {
    afficher_invites(ctx, vue);
    afficher_message_analyse(ctx, vue.message_analyse.as_deref());
    afficher_dialogue(ctx, vue.nom_courant.as_deref(), vue.replique.as_deref());
    if vue.capture {
        afficher_capture(ctx);
    }
    if vue.fin {
        afficher_fin(ctx, action);
    }
    if vue.opacite > 0.0 {
        afficher_fondu(ctx, vue.opacite);
    }
    if vue.pause {
        afficher_pause(ctx, action);
    }
}

fn afficher_invites(ctx: &egui::Context, vue: &VuePartie) {
    if let Some(nom) = &vue.invite {
        egui::Area::new(egui::Id::new("invite_interactif"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
            .show(ctx, |ui| {
                cadre_texte(ui, &format!("E : parler au {nom}"), couleur_pour_nom(nom));
            });
    }
    if vue.scan_en_cours {
        egui::Area::new(egui::Id::new("invite_scan"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
            .show(ctx, |ui| {
                cadre_texte(
                    ui,
                    "Analyse électromagnétique en cours...",
                    egui::Color32::from_rgb(0x4d, 0xc8, 0xd8),
                );
            });
    } else if vue.trace_a_portee {
        egui::Area::new(egui::Id::new("invite_trace"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
            .show(ctx, |ui| {
                cadre_texte(
                    ui,
                    "E : analyser la trace",
                    egui::Color32::from_rgb(0x4d, 0xc8, 0xd8),
                );
            });
    }
    if vue.objet_a_portee {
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
    if let Some((ramasses, requis)) = vue.progression {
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
}

fn afficher_message_analyse(ctx: &egui::Context, texte: Option<&str>) {
    let Some(texte) = texte else {
        return;
    };
    egui::Area::new(egui::Id::new("message_analyse"))
        .anchor(egui::Align2::CENTER_TOP, [0.0, 64.0])
        .show(ctx, |ui| {
            cadre_texte(ui, texte, egui::Color32::from_rgb(0x4d, 0xc8, 0xd8));
        });
}

fn afficher_dialogue(ctx: &egui::Context, nom: Option<&str>, texte: Option<&str>) {
    let (Some(nom), Some(texte)) = (nom, texte) else {
        return;
    };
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

fn afficher_ecran_menu(ctx: &egui::Context) -> ActionMenu {
    let mut action = ActionMenu::Aucune;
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
                if bouton_menu(ui, "Jouer").clicked() {
                    action = ActionMenu::Jouer;
                }
                ui.add_space(12.0);
                if bouton_menu(ui, "Quitter").clicked() {
                    action = ActionMenu::Quitter;
                }
            });
        });
    action
}

fn bouton_menu(ui: &mut egui::Ui, texte: &str) -> egui::Response {
    ui.add_sized(
        [190.0, 52.0],
        egui::Button::new(
            egui::RichText::new(texte)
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
    )
}

fn afficher_fin(ctx: &egui::Context, action: &mut ActionPartie) {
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
                        *action = ActionPartie::RevenirAuMenu;
                    }
                });
        });
}

fn afficher_pause(ctx: &egui::Context, action: &mut ActionPartie) {
    egui::Area::new(egui::Id::new("menu_pause"))
        .order(egui::Order::Foreground)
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
                        egui::RichText::new("Pause")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(32.0),
                    );
                    ui.add_space(12.0);
                    if ui.button("Revenir au menu").clicked() {
                        *action = ActionPartie::RevenirAuMenu;
                    }
                    ui.add_space(8.0);
                    if ui.button("Quitter").clicked() {
                        *action = ActionPartie::Quitter;
                    }
                    ui.add_space(8.0);
                    ui.label("Échap : reprendre");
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

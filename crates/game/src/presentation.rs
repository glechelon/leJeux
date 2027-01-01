use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use glam::Vec3;

use crate::menu::Menu;
use crate::session::SessionPartie;
use crate::simulation::gestions::EtatQuete;
use crate::simulation::inventaire::Monnaie;
use crate::simulation::schema::SceneDonnees;
use crate::simulation::DEMI_HAUTEUR_PERSONNAGE;
use crate::transition::Transition;

const COULEUR_PNJ_UI: egui::Color32 = egui::Color32::from_rgb(0x4d, 0xc8, 0xd8);
const COULEUR_REBELLE_UI: egui::Color32 = egui::Color32::from_rgb(0xe8, 0x8a, 0x5a);
const COLONNES_INVENTAIRE: usize = 12;
const LIGNES_INVENTAIRE: usize = 6;
const TAILLE_SLOT_INVENTAIRE: f32 = 48.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayPartie {
    Aucun,
    Journal,
    Inventaire,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EtatInterfacePartie {
    pub pause: bool,
    pub overlay: OverlayPartie,
}

#[derive(Default)]
struct VueInventaire {
    objets: Vec<(String, usize)>,
    kryptocoins: u32,
    egali_graines: u32,
}

struct VuePartie {
    invite: Option<String>,
    trace_a_portee: bool,
    progression_scan: Option<f32>,
    message_analyse: Option<String>,
    objet_a_portee: bool,
    progression: Option<(usize, usize)>,
    nom_courant: Option<String>,
    replique: Option<String>,
    capture: bool,
    fin: bool,
    pause: bool,
    overlay: OverlayPartie,
    journal: Vec<EtatQuete>,
    inventaire: VueInventaire,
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
    etat_interface: EtatInterfacePartie,
    dt: f32,
) -> ActionPartie {
    let pause = etat_interface.pause;
    let overlay = etat_interface.overlay;
    let monde = &session.monde;
    camera.definir_cible(monde.position_joueur() + Vec3::Y * (DEMI_HAUTEUR_PERSONNAGE * 0.75));
    camera.suivre_azimut(monde.orientation_joueur() + std::f32::consts::PI, dt);
    definir_bornes_camera(camera, &session.donnees);

    let interface_open = overlay != OverlayPartie::Aucun;
    let masquer_interactions = transition.active() || pause || interface_open;
    let (nom_interactif, replique, nom_courant) = if masquer_interactions {
        (None, None, None)
    } else {
        (
            monde.interactif_a_portee().map(str::to_owned),
            monde.replique_courante().map(str::to_owned),
            monde.interlocuteur_courant().map(str::to_owned),
        )
    };
    let fin = monde.fin_demandee() || fin_evenement;
    let invite = if fin || masquer_interactions {
        None
    } else {
        nom_interactif.filter(|_| replique.is_none())
    };
    let trace_a_portee = !fin
        && !masquer_interactions
        && invite.is_none()
        && replique.is_none()
        && monde.trace_a_portee();
    let progression_scan = if masquer_interactions {
        None
    } else {
        monde.scan_en_cours().map(|scan| scan.progression())
    };
    let scan_en_cours = progression_scan.is_some();
    let objet_a_portee = !fin
        && !masquer_interactions
        && invite.is_none()
        && replique.is_none()
        && !trace_a_portee
        && !scan_en_cours
        && monde.objet_a_portee();
    let message_analyse = if masquer_interactions {
        None
    } else {
        monde.message_analyse().map(str::to_owned)
    };
    let progression = if masquer_interactions {
        None
    } else {
        monde.gestionnaire_quetes().progression_active()
    };
    let capture = monde.capture_demandee();
    let opacite = transition.opacite();
    let mut action = ActionPartie::Aucune;
    let quetes_acceptees = monde.gestionnaire_quetes().ids_quetes_acceptees();
    let maillages = session
        .scene
        .maillages(monde.position_joueur(), &quetes_acceptees);
    let (journal, inventaire) = if interface_open {
        let journal = monde.gestionnaire_quetes().journal();
        let objets = monde
            .inventaire()
            .objets()
            .into_iter()
            .map(|(id, quantite)| {
                let nom = monde
                    .gestionnaire_quetes()
                    .definition(&id)
                    .map(|definition| definition.nom.clone())
                    .unwrap_or_else(|| id.clone());
                (nom, quantite)
            })
            .collect();
        let inventaire = VueInventaire {
            objets,
            kryptocoins: monde.inventaire().solde(Monnaie::Kryptocoin),
            egali_graines: monde.inventaire().solde(Monnaie::Graine),
        };
        (journal, inventaire)
    } else {
        (Vec::new(), VueInventaire::default())
    };
    let vue = VuePartie {
        invite,
        trace_a_portee,
        progression_scan,
        message_analyse,
        objet_a_portee,
        progression,
        nom_courant,
        replique,
        capture,
        fin,
        pause,
        overlay,
        journal,
        inventaire,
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
    match vue.overlay {
        OverlayPartie::Aucun => {}
        OverlayPartie::Journal => afficher_journal(ctx, &vue.journal),
        OverlayPartie::Inventaire => afficher_inventaire(ctx, &vue.inventaire),
    }
    if vue.pause {
        afficher_pause(ctx, action);
    }
}

fn afficher_journal(ctx: &egui::Context, quetes: &[EtatQuete]) {
    egui::Area::new(egui::Id::new("journal_quete"))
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
                        egui::RichText::new("Journal de quête")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(28.0),
                    );
                    ui.add_space(12.0);
                    for quete in quetes {
                        let statut = if quete.terminee {
                            "Terminée"
                        } else if quete.acceptee {
                            "En cours"
                        } else {
                            "Disponible"
                        };
                        let progression = quete
                            .progression
                            .map(|(ramasses, requis)| format!(" ({ramasses}/{requis})"))
                            .unwrap_or_default();
                        ui.label(format!("{} — {statut}{progression}", quete.nom));
                    }
                    ui.add_space(12.0);
                    ui.label("J ou Échap : fermer");
                });
        });
}

fn afficher_inventaire(ctx: &egui::Context, inventaire: &VueInventaire) {
    egui::Area::new(egui::Id::new("inventaire_joueur"))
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
                    ui.set_width(680.0);
                    ui.label(
                        egui::RichText::new("Inventaire")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(28.0),
                    );
                    ui.add_space(12.0);
                    egui::Grid::new("grille_inventaire")
                        .num_columns(COLONNES_INVENTAIRE)
                        .spacing([4.0, 4.0])
                        .show(ui, |ui| {
                            for index in 0..(COLONNES_INVENTAIRE * LIGNES_INVENTAIRE) {
                                let objet = inventaire
                                    .objets
                                    .get(index)
                                    .map(|(nom, quantite)| (nom.as_str(), *quantite));
                                afficher_slot_inventaire(ui, objet);
                                if (index + 1) % COLONNES_INVENTAIRE == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                    ui.add_space(12.0);
                    ui.label(format!(
                        "{} : {}",
                        Monnaie::Kryptocoin.nom(),
                        inventaire.kryptocoins
                    ));
                    ui.label(format!(
                        "{} : {}",
                        Monnaie::Graine.nom(),
                        inventaire.egali_graines
                    ));
                    ui.add_space(12.0);
                    ui.label("I ou Échap : fermer");
                });
        });
}

fn afficher_slot_inventaire(ui: &mut egui::Ui, objet: Option<(&str, usize)>) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(TAILLE_SLOT_INVENTAIRE, TAILLE_SLOT_INVENTAIRE),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(0x14, 0x1d, 0x18));
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x4d, 0x6b, 0x55)),
        egui::StrokeKind::Inside,
    );
    if let Some((nom, quantite)) = objet {
        let icone = rect.shrink(12.0);
        painter.rect_filled(icone, 2.0, egui::Color32::from_rgb(0x8f, 0xd8, 0x9a));
        painter.rect_stroke(
            icone,
            2.0,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.right_bottom() - egui::vec2(4.0, 4.0),
            egui::Align2::RIGHT_BOTTOM,
            quantite.to_string(),
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        );
        let _ = response.on_hover_text(nom.to_owned());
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
    if let Some(progression) = vue.progression_scan {
        afficher_jauge_scan(ctx, progression);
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

fn afficher_jauge_scan(ctx: &egui::Context, progression: f32) {
    egui::Area::new(egui::Id::new("invite_scan"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
        .show(ctx, |ui| {
            ui.add(
                egui::ProgressBar::new(progression.clamp(0.0, 1.0))
                    .text(format!(
                        "Analyse : {} %",
                        (progression * 100.0).round() as u32
                    ))
                    .desired_width(320.0),
            );
            ui.label("Maintiens E pour analyser");
        });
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

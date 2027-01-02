use engine::camera::CameraOrbitale;
use engine::graphique::ContexteGraphique;
use glam::Vec3;

use crate::menu::Menu;
use crate::session::SessionPartie;
use crate::simulation::gestions::EtatQuete;
use crate::simulation::inventaire::Monnaie;
use crate::simulation::schema::SceneDonnees;
use crate::simulation::{CommandeChat, SourceScan, DEMI_HAUTEUR_PERSONNAGE};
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionPartie {
    Aucune,
    RevenirAuMenu,
    Quitter,
    Chat(CommandeChat),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayPartie {
    Aucun,
    Journal,
    Inventaire,
    Chat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConfirmationPoursuite {
    quete: String,
    trace: String,
}

impl ConfirmationPoursuite {
    fn commande(&self) -> CommandeChat {
        CommandeChat::PoursuivreRebelle {
            quete: self.quete.clone(),
            trace: self.trace.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FocusConfirmation {
    #[default]
    Oui,
    Non,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuteurChat {
    Jouteur,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MessageChat {
    auteur: AuteurChat,
    texte: String,
}

#[derive(Default)]
pub struct EtatChat {
    historique: Vec<MessageChat>,
    confirmation: Option<ConfirmationPoursuite>,
    focus_confirmation: FocusConfirmation,
}

pub struct EtatInterfacePartie<'a> {
    pub pause: bool,
    pub overlay: OverlayPartie,
    pub chat: &'a mut EtatChat,
}

#[derive(Default)]
struct VueInventaire {
    objets: Vec<(String, usize)>,
    kryptocoins: u32,
    egali_graines: u32,
}

struct VueChat {
    commande_courante: Option<CommandeChat>,
    progression: Option<(SourceScan, f32)>,
}

impl EtatChat {
    pub fn enregistrer_commande(&mut self, commande: &CommandeChat) {
        let (demande, reponse) = match commande {
            CommandeChat::AnalyserTrace { trace, .. } => {
                let nom = nom_trace(trace);
                (
                    format!("Demande d'analyse de la {nom}."),
                    format!("Je lance tout de suite l'analyse de la {nom}."),
                )
            }
            CommandeChat::PoursuivreRebelle { .. } => (
                "Demande de poursuite du rebelle.".to_owned(),
                "Je me rends au rebelle.".to_owned(),
            ),
        };
        self.historique.push(MessageChat {
            auteur: AuteurChat::Jouteur,
            texte: demande,
        });
        self.historique.push(MessageChat {
            auteur: AuteurChat::Assistant,
            texte: reponse,
        });
        self.confirmation = None;
        self.reinitialiser_navigation();
    }

    pub fn ajouter_message_assistant(&mut self, texte: String) {
        self.historique.push(MessageChat {
            auteur: AuteurChat::Assistant,
            texte,
        });
    }

    pub fn demander_confirmation(&mut self, quete: String, trace: String) {
        self.confirmation = Some(ConfirmationPoursuite { quete, trace });
        self.focus_confirmation = FocusConfirmation::Oui;
        self.historique.push(MessageChat {
            auteur: AuteurChat::Assistant,
            texte: "Voulez-vous poursuivre la cible ?".to_owned(),
        });
    }

    pub fn annuler_confirmation(&mut self) {
        if self.confirmation.take().is_some() {
            self.historique.push(MessageChat {
                auteur: AuteurChat::Jouteur,
                texte: "Non.".to_owned(),
            });
            self.historique.push(MessageChat {
                auteur: AuteurChat::Assistant,
                texte: "Confirmation annulée.".to_owned(),
            });
        }
        self.focus_confirmation = FocusConfirmation::Oui;
    }

    fn activer_bouton(&mut self, vue: &VueChat) -> Option<CommandeChat> {
        if vue.progression.is_some() {
            return None;
        }
        if let Some(confirmation) = self.confirmation.clone() {
            return match self.focus_confirmation {
                FocusConfirmation::Oui => Some(confirmation.commande()),
                FocusConfirmation::Non => {
                    self.annuler_confirmation();
                    None
                }
            };
        }
        vue.commande_courante.clone()
    }

    fn synchroniser_confirmation(&mut self, commande: Option<&CommandeChat>) {
        let Some(confirmation) = self.confirmation.clone() else {
            return;
        };
        let valide = matches!(
            commande,
            Some(CommandeChat::PoursuivreRebelle { quete, trace })
                if quete == &confirmation.quete && trace == &confirmation.trace
        );
        if !valide {
            self.confirmation = None;
            self.focus_confirmation = FocusConfirmation::Oui;
            self.historique.push(MessageChat {
                auteur: AuteurChat::Assistant,
                texte: "Confirmation annulée.".to_owned(),
            });
        }
    }

    pub fn signaler_indisponible(&mut self) {
        self.historique.push(MessageChat {
            auteur: AuteurChat::Assistant,
            texte: "Commande indisponible pour le moment.".to_owned(),
        });
    }

    pub(crate) fn reinitialiser_navigation(&mut self) {
        self.focus_confirmation = FocusConfirmation::Oui;
    }
}

fn nom_trace(identifiant: &str) -> String {
    identifiant
        .strip_prefix("trace_rebelle_")
        .map(|suffixe| format!("trace rebel {suffixe}"))
        .unwrap_or_else(|| identifiant.to_owned())
}

struct VuePartie {
    invite: Option<String>,
    trace_a_portee: bool,
    scan_disponible: bool,
    progression_scan: Option<(SourceScan, f32)>,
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
    chat: VueChat,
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
    etat_interface: EtatInterfacePartie<'_>,
    dt: f32,
) -> ActionPartie {
    let pause = etat_interface.pause;
    let overlay = etat_interface.overlay;
    let etat_chat = etat_interface.chat;
    let monde = &session.monde;
    etat_chat.synchroniser_confirmation(monde.commande_chat_courante().as_ref());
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
        monde
            .scan_en_cours()
            .map(|scan| (scan.source, scan.progression()))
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
    let overlay_donnees = matches!(overlay, OverlayPartie::Journal | OverlayPartie::Inventaire);
    let (journal, inventaire) = if overlay_donnees {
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
        scan_disponible: monde.scan_disponible(),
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
        chat: VueChat {
            commande_courante: monde.commande_chat_courante(),
            progression: monde
                .scan_en_cours()
                .map(|scan| (scan.source, scan.progression())),
        },
        opacite,
    };

    contexte.presenter(
        camera,
        &maillages,
        Some(|ctx: &egui::Context| {
            afficher_interface_partie(ctx, &vue, &mut action, etat_chat);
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

fn afficher_interface_partie(
    ctx: &egui::Context,
    vue: &VuePartie,
    action: &mut ActionPartie,
    etat_chat: &mut EtatChat,
) {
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
        OverlayPartie::Chat => afficher_chat(ctx, &vue.chat, etat_chat, action),
    }
    if vue.pause {
        afficher_pause(ctx, action);
    }
}

fn afficher_chat(
    ctx: &egui::Context,
    vue: &VueChat,
    etat: &mut EtatChat,
    action: &mut ActionPartie,
) {
    gerer_navigation_chat(ctx, vue, etat, action);

    egui::Area::new(egui::Id::new("chat_ia"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_TOP, [-24.0, 24.0])
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(egui::Color32::from_black_alpha(220))
                .stroke(egui::Stroke::new(
                    2.0_f32,
                    egui::Color32::from_rgb(0x4d, 0xc8, 0xd8),
                ))
                .corner_radius(10.0)
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.set_width(640.0);
                    ui.label(
                        egui::RichText::new("Chat IA cyberpunk")
                            .color(egui::Color32::WHITE)
                            .strong()
                            .size(28.0),
                    );
                    ui.add_space(12.0);
                    if etat.confirmation.is_none() && vue.progression.is_none() {
                        if let Some(commande) = vue.commande_courante.clone() {
                            let texte = match &commande {
                                CommandeChat::AnalyserTrace { .. } => "Analyser la trace",
                                CommandeChat::PoursuivreRebelle { .. } => "Poursuivre le rebelle",
                            };
                            if ui.selectable_label(true, texte).clicked() {
                                *action = ActionPartie::Chat(commande);
                            }
                        } else {
                            ui.label("Aucune action disponible.");
                        }
                    }

                    if let Some((source, progression)) = vue.progression {
                        let texte = match source {
                            SourceScan::Assistant => "Analyse de l'assistant",
                            SourceScan::ToucheE => "Analyse E",
                        };
                        ui.add(
                            egui::ProgressBar::new(progression.clamp(0.0, 1.0))
                                .text(format!(
                                    "{texte} : {} %",
                                    (progression * 100.0).round() as u32
                                ))
                                .desired_width(620.0),
                        );
                    }
                    ui.add_space(8.0);
                    ui.label("ZQSD : déplacer • E : valider • C/Échap : fermer");
                    ui.separator();
                    ui.label("Historique");
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            let debut = etat.historique.len().saturating_sub(6);
                            for message in &etat.historique[debut..] {
                                let (auteur, couleur) = match message.auteur {
                                    AuteurChat::Jouteur => {
                                        ("Jouteur", egui::Color32::from_rgb(0x4d, 0xc8, 0xd8))
                                    }
                                    AuteurChat::Assistant => {
                                        ("Assistant", egui::Color32::from_rgb(0x8f, 0xd8, 0x9a))
                                    }
                                };
                                ui.label(
                                    egui::RichText::new(format!("{auteur} : {}", message.texte))
                                        .color(couleur)
                                        .size(16.0),
                                );
                            }
                        });
                    if etat.confirmation.is_some() {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    etat.focus_confirmation == FocusConfirmation::Oui,
                                    "Oui",
                                )
                                .clicked()
                            {
                                etat.focus_confirmation = FocusConfirmation::Oui;
                                if let Some(commande) = etat.activer_bouton(vue) {
                                    *action = ActionPartie::Chat(commande);
                                }
                            }
                            if ui
                                .selectable_label(
                                    etat.focus_confirmation == FocusConfirmation::Non,
                                    "Non",
                                )
                                .clicked()
                            {
                                etat.focus_confirmation = FocusConfirmation::Non;
                                etat.annuler_confirmation();
                            }
                            ui.label("Flèches : choisir • E : valider");
                        });
                    }
                });
        });
}

fn gerer_navigation_chat(
    ctx: &egui::Context,
    vue: &VueChat,
    etat: &mut EtatChat,
    action: &mut ActionPartie,
) {
    if egui::Popup::is_any_open(ctx) {
        return;
    }
    let gauche = touche_pressee(ctx, egui::Key::ArrowLeft);
    let droite = touche_pressee(ctx, egui::Key::ArrowRight);
    let haut = touche_pressee(ctx, egui::Key::ArrowUp);
    let bas = touche_pressee(ctx, egui::Key::ArrowDown);

    if etat.confirmation.is_some() {
        if gauche || haut {
            etat.focus_confirmation = FocusConfirmation::Oui;
        }
        if droite || bas {
            etat.focus_confirmation = FocusConfirmation::Non;
        }
    }
    if touche_pressee(ctx, egui::Key::E) {
        if let Some(commande) = etat.activer_bouton(vue) {
            *action = ActionPartie::Chat(commande);
        }
    }
}

fn touche_pressee(ctx: &egui::Context, touche: egui::Key) -> bool {
    ctx.input_mut(|input| {
        let mut pressee = false;
        input.events.retain(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } if *key == touche && modifiers.matches_logically(egui::Modifiers::NONE) => {
                pressee |= !repeat;
                false
            }
            _ => true,
        });
        pressee
    })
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
    if let Some((source, progression)) = vue.progression_scan {
        afficher_jauge_scan(ctx, source, progression);
    } else if vue.trace_a_portee {
        let invite = if vue.scan_disponible {
            "E : analyser la trace"
        } else {
            "C : analyser avec le chat"
        };
        egui::Area::new(egui::Id::new("invite_trace"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
            .show(ctx, |ui| {
                cadre_texte(ui, invite, egui::Color32::from_rgb(0x4d, 0xc8, 0xd8));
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

fn afficher_jauge_scan(ctx: &egui::Context, source: SourceScan, progression: f32) {
    egui::Area::new(egui::Id::new("invite_scan"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
        .show(ctx, |ui| {
            let (titre, instruction) = match source {
                SourceScan::Assistant => ("Analyse de l'assistant", "Attente de 3 secondes"),
                SourceScan::ToucheE => ("Analyse", "Maintiens E pour analyser"),
            };
            ui.add(
                egui::ProgressBar::new(progression.clamp(0.0, 1.0))
                    .text(format!(
                        "{titre} : {} %",
                        (progression * 100.0).round() as u32
                    ))
                    .desired_width(320.0),
            );
            ui.label(instruction);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn vue_chat_pour_test() -> VueChat {
        VueChat {
            commande_courante: Some(CommandeChat::PoursuivreRebelle {
                quete: "poursuite_rebelle".to_owned(),
                trace: "trace_rebelle_1".to_owned(),
            }),
            progression: None,
        }
    }

    #[test]
    fn chat_dessine_son_bouton_contextuel() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;
        let entree = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };

        let sortie = contexte.run(entree, |ctx| {
            afficher_chat(ctx, &vue, &mut etat, &mut action);
        });

        assert!(!sortie.shapes.is_empty());
    }

    fn entree_clavier(touche: egui::Key) -> egui::RawInput {
        let mut entree = entree_clavier_avec_repeat(touche, false);
        entree.events.push(egui::Event::Key {
            key: touche,
            physical_key: Some(touche),
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        entree
    }

    fn entree_clavier_avec_repeat(touche: egui::Key, repeat: bool) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            events: vec![egui::Event::Key {
                key: touche,
                physical_key: Some(touche),
                pressed: true,
                repeat,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    fn taper(
        contexte: &egui::Context,
        vue: &VueChat,
        etat: &mut EtatChat,
        action: &mut ActionPartie,
        touche: egui::Key,
    ) {
        let _ = contexte.run(entree_clavier(touche), |ctx| {
            afficher_chat(ctx, vue, etat, action);
        });
    }

    #[test]
    fn e_active_le_bouton_contextuel() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;

        taper(&contexte, &vue, &mut etat, &mut action, egui::Key::E);

        assert!(matches!(
            action,
            ActionPartie::Chat(CommandeChat::PoursuivreRebelle { .. })
        ));
    }

    #[test]
    fn les_fleches_choisissent_oui_ou_non() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());
        assert_eq!(etat.focus_confirmation, FocusConfirmation::Oui);
        assert_eq!(
            etat.historique.last().map(|message| message.texte.as_str()),
            Some("Voulez-vous poursuivre la cible ?")
        );

        taper(
            &contexte,
            &vue,
            &mut etat,
            &mut action,
            egui::Key::ArrowRight,
        );
        assert_eq!(etat.focus_confirmation, FocusConfirmation::Non);
        taper(
            &contexte,
            &vue,
            &mut etat,
            &mut action,
            egui::Key::ArrowLeft,
        );
        assert_eq!(etat.focus_confirmation, FocusConfirmation::Oui);
    }

    #[test]
    fn les_repetitions_e_ne_soumettent_pas() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;

        let _ = contexte.run(entree_clavier_avec_repeat(egui::Key::E, false), |ctx| {
            afficher_chat(ctx, &vue, &mut etat, &mut action);
        });
        assert!(matches!(action, ActionPartie::Chat(_)));

        action = ActionPartie::Aucune;
        let _ = contexte.run(entree_clavier_avec_repeat(egui::Key::E, true), |ctx| {
            afficher_chat(ctx, &vue, &mut etat, &mut action);
        });
        assert!(matches!(action, ActionPartie::Aucune));
    }

    #[test]
    fn e_confirme_la_poursuite() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());

        taper(&contexte, &vue, &mut etat, &mut action, egui::Key::E);

        assert!(matches!(
            action,
            ActionPartie::Chat(CommandeChat::PoursuivreRebelle { .. })
        ));
    }

    #[test]
    fn e_annule_la_poursuite_quand_non_est_selectionne() {
        let contexte = egui::Context::default();
        let vue = vue_chat_pour_test();
        let mut etat = EtatChat::default();
        let mut action = ActionPartie::Aucune;
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());
        taper(
            &contexte,
            &vue,
            &mut etat,
            &mut action,
            egui::Key::ArrowRight,
        );

        taper(&contexte, &vue, &mut etat, &mut action, egui::Key::E);

        assert!(etat.confirmation.is_none());
        assert!(matches!(action, ActionPartie::Aucune));
        assert_eq!(
            etat.historique.last().map(|message| message.texte.as_str()),
            Some("Confirmation annulée.")
        );
    }

    #[test]
    fn reinitialiser_la_navigation_conserve_historique_et_confirmation() {
        let mut etat = EtatChat::default();
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());
        etat.focus_confirmation = FocusConfirmation::Non;
        let historique = etat.historique.clone();
        let confirmation = etat.confirmation.clone();

        etat.reinitialiser_navigation();

        assert_eq!(etat.focus_confirmation, FocusConfirmation::Oui);
        assert_eq!(etat.confirmation, confirmation);
        assert_eq!(etat.historique, historique);
    }

    #[test]
    fn aucune_commande_n_est_acceptee_pendant_un_scan() {
        let mut vue = vue_chat_pour_test();
        vue.progression = Some((SourceScan::Assistant, 0.5));
        let mut etat = EtatChat::default();
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());

        assert!(etat.activer_bouton(&vue).is_none());
    }

    #[test]
    fn confirmation_est_purgee_quand_la_cible_change() {
        let mut etat = EtatChat::default();
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());
        let courante = CommandeChat::PoursuivreRebelle {
            quete: "poursuite_rebelle".to_owned(),
            trace: "trace_rebelle_1".to_owned(),
        };
        etat.synchroniser_confirmation(Some(&courante));
        assert!(etat.confirmation.is_some());

        let nouvelle = CommandeChat::AnalyserTrace {
            quete: "poursuite_rebelle".to_owned(),
            trace: "trace_rebelle_2".to_owned(),
        };
        etat.synchroniser_confirmation(Some(&nouvelle));

        assert!(etat.confirmation.is_none());
        assert_eq!(
            etat.historique.last().map(|message| message.texte.as_str()),
            Some("Confirmation annulée.")
        );
    }

    #[test]
    fn confirmation_est_purgee_sans_cible_courante() {
        let mut etat = EtatChat::default();
        etat.demander_confirmation("poursuite_rebelle".to_owned(), "trace_rebelle_1".to_owned());

        etat.synchroniser_confirmation(None);

        assert!(etat.confirmation.is_none());
    }

    #[test]
    fn historique_affiche_les_deux_messages_demande() {
        let mut etat = EtatChat::default();

        etat.enregistrer_commande(&CommandeChat::AnalyserTrace {
            quete: "poursuite_rebelle".to_owned(),
            trace: "trace_rebelle_1".to_owned(),
        });

        assert_eq!(etat.historique.len(), 2);
        assert_eq!(etat.historique[0].auteur, AuteurChat::Jouteur);
        assert_eq!(
            etat.historique[0].texte,
            "Demande d'analyse de la trace rebel 1."
        );
        assert_eq!(etat.historique[1].auteur, AuteurChat::Assistant);
        assert_eq!(
            etat.historique[1].texte,
            "Je lance tout de suite l'analyse de la trace rebel 1."
        );
    }
}

use glam::Vec3;

use engine::application::EntreesClavier;
use engine::camera::CameraOrbitale;
use engine::pas_fixe::PasFixe;
use game::simulation::{Entrees, Monde, DEMI_HAUTEUR_PERSONNAGE};

const DT: f32 = 1.0 / 60.0;

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,sctk_adwaita=off,calloop=off"),
    )
    .init();

    let mut scene: Option<game::scene::Scene> = None;
    let mut monde: Option<Monde> = None;
    let mut pas_fixe = PasFixe::nouveau(DT);
    let donnees_scene = game::simulation::schema::SceneDonnees::charger()
        .expect("chargement de la scène cyberpunk");

    engine::application::demarrer(
        "Le Jeux — M4a",
        CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0),
        Box::new(move |contexte, camera, entrees, dt| {
            let scene = scene.get_or_insert_with(|| {
                let construite = game::scene::Scene::construire(
                    &donnees_scene,
                    &contexte.device,
                    &contexte.queue,
                    contexte.dispositions(),
                )
                .expect("construction de la scène");
                contexte.definir_ambiance(&contexte.queue, construite.ambiance());
                construite
            });
            let monde = monde.get_or_insert_with(|| Monde::nouveau(&donnees_scene));

            monde.azimut_camera = camera.azimut();
            let entrees_jeu = vers_entrees(entrees);
            for _ in 0..pas_fixe.avancer(dt as f32) {
                monde.mettre_a_jour(DT, &entrees_jeu);
                scene.mettre_a_jour_animations(
                    DT,
                    monde.vitesse_horizontale_joueur(),
                    monde.joueur_au_sol(),
                );
            }

            if entrees.interagir {
                monde.interagir();
            }
            scene.synchroniser_interlocuteurs(&monde.etats_interlocuteurs());

            camera.definir_cible(
                monde.position_joueur() + Vec3::Y * (DEMI_HAUTEUR_PERSONNAGE * 0.75),
            );

            let nom_interactif = monde.interactif_a_portee().map(str::to_owned);
            let replique = monde.replique_courante().map(str::to_owned);
            let nom_courant = monde.interlocuteur_courant().map(str::to_owned);
            let invite = nom_interactif.filter(|_| replique.is_none());
            contexte.rendre(
                camera,
                &scene.maillages(monde.position_joueur()),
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
                    if monde.capture_demandee() {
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
                }),
            );
        }),
    )
    .expect("boucle d'application");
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

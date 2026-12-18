use glam::Vec3;

use engine::application::EntreesClavier;
use engine::camera::CameraOrbitale;
use engine::pas_fixe::PasFixe;
use game::simulation::{Entrees, Monde};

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
        "Le Jeux — M3c",
        CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0),
        Box::new(move |contexte, camera, entrees, dt| {
            let scene = scene.get_or_insert_with(|| {
                game::scene::Scene::construire(
                    &donnees_scene,
                    &contexte.device,
                    &contexte.queue,
                    contexte.dispositions(),
                )
                .expect("construction de la scène")
            });
            let monde = monde.get_or_insert_with(|| Monde::nouveau(&donnees_scene));

            monde.azimut_camera = camera.azimut();
            for _ in 0..pas_fixe.avancer(dt as f32) {
                monde.mettre_a_jour(DT, &vers_entrees(entrees));
            }

            camera.definir_cible(monde.position_personnage() + Vec3::Y * 0.8);

            let rebelle_a_portee = monde.rebelle_a_portee();
            contexte.rendre(
                camera,
                &scene.maillages(monde.position_personnage()),
                Some(|ctx: &egui::Context| {
                    if rebelle_a_portee {
                        egui::Area::new(egui::Id::new("invite_rebelle"))
                            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
                            .show(ctx, |ui| {
                                ui.label("E : communiquer avec le rebel");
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

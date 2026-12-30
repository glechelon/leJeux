use engine::camera::CameraOrbitale;
use glam::Vec3;

use game::jeu::Jeu;

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,sctk_adwaita=off,calloop=off"),
    )
    .init();

    let mut jeu = Jeu::nouveau();
    engine::application::demarrer(
        "Le Jeux — M4b4",
        CameraOrbitale::nouvelle(Vec3::new(0.0, 1.0, 0.0), 5.0),
        Box::new(move |contexte, camera, entrees, dt| {
            jeu.image(contexte, camera, entrees, dt);
        }),
    )
    .expect("boucle d'application");
}

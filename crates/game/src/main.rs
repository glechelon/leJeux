mod scene;

use glam::Vec3;

use engine::camera::CameraOrbitale;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    let mut scene: Option<scene::Scene> = None;

    engine::application::demarrer(
        "Le Jeux — M1",
        CameraOrbitale::nouvelle(Vec3::new(0.0, 0.5, 0.0), 4.0),
        Box::new(move |contexte, camera, _temps| {
            let scene = scene.get_or_insert_with(|| scene::construire(&contexte.device));
            contexte.rendre(camera, &[&scene.cube, &scene.sol]);
        }),
    )
    .expect("boucle d'application");
}

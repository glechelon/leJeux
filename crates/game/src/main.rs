//! `game` — logique et contenu du jeu. Point d'entrée du binaire.

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    engine::app::run("Le Jeux — M0", Box::new(|gpu, t| {
        // Fond animé : dégradé lent pour vérifier que la boucle de rendu
        // tourne réellement (et pas seulement qu'une fenêtre s'ouvre).
        let r = 0.5 + 0.5 * (t * 0.4).sin();
        let g = 0.5 + 0.5 * (t * 0.4 + 2.0).sin();
        let b = 0.5 + 0.5 * (t * 0.4 + 4.0).sin();
        if let Err(e) = gpu.render([r, g, b, 1.0]) {
            log::error!("erreur de rendu: {e}");
        }
    }))
    .expect("boucle d'application");
}

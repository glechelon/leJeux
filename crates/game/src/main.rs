fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    engine::application::demarrer(
        "Le Jeux — M0",
        Box::new(|contexte, temps| {
            let r = 0.5 + 0.5 * (temps * 0.4).sin();
            let g = 0.5 + 0.5 * (temps * 0.4 + 2.0).sin();
            let b = 0.5 + 0.5 * (temps * 0.4 + 4.0).sin();
            if let Err(e) = contexte.rendre([r, g, b, 1.0]) {
                log::error!("erreur de rendu: {e}");
            }
        }),
    )
    .expect("boucle d'application");
}

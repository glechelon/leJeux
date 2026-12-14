use super::*;

use super::schema::SceneDonnees;

const DT: f32 = 1.0 / 60.0;

fn monde_neuf() -> Monde {
    let scene = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    Monde::nouveau(&scene)
}

fn avancer_pendant(monde: &mut Monde, secondes: f32) {
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    let nombre_frames = (secondes / DT) as u32;
    for _ in 0..nombre_frames {
        monde.mettre_a_jour(DT, &entrees);
    }
}

#[test]
fn le_personnage_avance_vers_le_nord() {
    let mut monde = monde_neuf();
    let position_initiale = monde.position_personnage();

    avancer_pendant(&mut monde, 1.0);

    let deplacement = monde.position_personnage() - position_initiale;
    assert!(
        deplacement.z < -1.0,
        "déplacement insuffisant: {deplacement}"
    );
    assert!(deplacement.x.abs() < 0.1);
}

#[test]
fn le_personnage_reste_au_sol() {
    let mut monde = monde_neuf();

    avancer_pendant(&mut monde, 2.0);

    assert!(monde.personnage_au_sol());
    assert!(monde.position_personnage().y < 1.5);
}

#[test]
fn le_personnage_ne_traverse_pas_le_mur() {
    let mut monde = monde_neuf();

    avancer_pendant(&mut monde, 3.0);

    assert!(
        monde.distance_personnage_mur() < 0.5,
        "distance au mur: {}",
        monde.distance_personnage_mur()
    );
}

#[test]
fn la_gravite_fait_tomber_le_personnage_hors_du_sol() {
    let mut monde = monde_neuf();
    monde.teleporter_personnage(glam::Vec3::new(0.0, 5.0, 0.0));

    let entrees = Entrees::default();
    for _ in 0..30 {
        monde.mettre_a_jour(DT, &entrees);
    }
    let y_en_chute = monde.position_personnage().y;
    assert!(
        y_en_chute < 4.0,
        "le personnage doit tomber: y={y_en_chute}"
    );

    for _ in 0..90 {
        monde.mettre_a_jour(DT, &entrees);
    }
    assert!(monde.personnage_au_sol(), "le personnage doit atterrir");
    let y_atterri = monde.position_personnage().y;
    assert!(
        (y_atterri - 0.85).abs() < 0.1,
        "le personnage doit reposer sur le sol: y={y_atterri}"
    );
}

#[test]
fn le_rebelle_est_detecte_a_portee_et_pas_ailleurs() {
    let scene = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    let position_rebelle = scene.rebelle.as_ref().expect("rebelle placé").position;
    let mut monde = Monde::nouveau(&scene);

    let a_portee = |monde: &mut Monde, position: glam::Vec3| {
        monde.teleporter_personnage(position);
        for _ in 0..5 {
            monde.mettre_a_jour(DT, &Entrees::default());
        }
        monde.rebelle_a_portee()
    };

    assert!(
        a_portee(&mut monde, position_rebelle + glam::Vec3::X * 1.0),
        "à 1 m: dans la portée"
    );
    assert!(
        !a_portee(&mut monde, position_rebelle + glam::Vec3::X * 3.0),
        "à 3 m: hors de portée"
    );
}

#[test]
fn le_rebelle_bloque_le_passage() {
    let scene = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    let position_rebelle = scene.rebelle.as_ref().expect("rebelle placé").position;
    let mut monde = Monde::nouveau(&scene);

    monde.teleporter_personnage(position_rebelle + glam::Vec3::Z * 1.0);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    for _ in 0..120 {
        monde.mettre_a_jour(DT, &entrees);
    }

    let ecart = monde.position_personnage() - position_rebelle;
    assert!(
        ecart.length() > 0.6,
        "le personnage ne doit pas traverser le rebelle: écart={ecart}"
    );
}

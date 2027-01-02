use super::*;

use super::monde::message_localisation_rebelle;
use super::schema::SceneDonnees;
use crate::simulation::evenements::EvenementJeu;
use crate::simulation::inventaire::Monnaie;
use glam::Vec3;

const DT: f32 = 1.0 / 60.0;

fn scene_embarquee() -> anyhow::Result<SceneDonnees> {
    let palette = crate::palette::Palette::analyser(crate::palette::Palette::embarquee())
        .expect("palette embarquée");
    SceneDonnees::analyser(SceneDonnees::embarquee(), &palette)
}

fn monde_neuf() -> Monde {
    let scene = scene_embarquee().expect("scène embarquée");
    Monde::nouveau(&scene)
}

fn scene_prairie() -> anyhow::Result<SceneDonnees> {
    let palette = crate::palette::Palette::analyser(crate::palette::Palette::embarquee())
        .expect("palette embarquée");
    SceneDonnees::analyser(SceneDonnees::prairie_embarquee(), &palette)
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

fn accepter_quete_pnj(monde: &mut Monde) {
    if monde
        .gestionnaire_quetes()
        .quete_acceptee("poursuite_rebelle")
    {
        return;
    }
    let position = monde.position_interlocuteur("PNJ").expect("PNJ présent");
    monde.teleporter_joueur(position + Vec3::X);
    for _ in 0..5 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    for _ in 0..4 {
        monde.interagir();
    }
    assert!(monde
        .gestionnaire_quetes()
        .quete_acceptee("poursuite_rebelle"));
}

fn dialoguer_rebelle(monde: &mut Monde, nombre_repliques: usize) {
    accepter_quete_pnj(monde);
    let position = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle présent");
    monde.teleporter_joueur(position + Vec3::new(1.0, DEMI_HAUTEUR_PERSONNAGE, 0.0));
    for _ in 0..5 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    for _ in 0..=nombre_repliques {
        monde.interagir();
    }
}

fn analyser_trace_courante(monde: &mut Monde) {
    let position = monde.position_trace_active().expect("trace active");
    monde.teleporter_joueur(Vec3::new(position.x, DEMI_HAUTEUR_PERSONNAGE, position.z));
    for _ in 0..3 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    monde.debloquer_scan();
    assert!(monde.trace_a_portee(), "trace à portée");
    monde.interagir();
    assert!(monde.scan_en_cours().is_some(), "scan démarré");
    let entrees_scan = Entrees {
        interagir_maintenu: true,
        ..Default::default()
    };
    for _ in 0..200 {
        monde.mettre_a_jour(DT, &entrees_scan);
    }
    assert!(monde.scan_en_cours().is_none(), "scan terminé");
    assert!(monde.message_analyse().is_some(), "position révélée");
}

#[test]
fn le_scan_se_met_en_pause_sans_e_maintenu() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    monde.debloquer_scan();
    let position = monde.position_trace_active().expect("trace active");
    monde.teleporter_joueur(Vec3::new(position.x, DEMI_HAUTEUR_PERSONNAGE, position.z));
    for _ in 0..3 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    monde.interagir();
    assert!(monde.scan_en_cours().is_some());

    for _ in 0..60 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert_eq!(
        monde.scan_en_cours().expect("scan en pause").progression(),
        0.0
    );

    let entrees_scan = Entrees {
        interagir_maintenu: true,
        ..Default::default()
    };
    for _ in 0..90 {
        monde.mettre_a_jour(DT, &entrees_scan);
    }
    let progression = monde.scan_en_cours().expect("scan actif").progression();
    assert!(progression > 0.0);

    for _ in 0..60 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert_eq!(
        monde.scan_en_cours().expect("scan en pause").progression(),
        progression
    );

    for _ in 0..120 {
        monde.mettre_a_jour(DT, &entrees_scan);
    }
    assert!(monde.scan_en_cours().is_none());
    assert!(!monde.consommer_evenements().iter().any(|evenement| {
        matches!(
            evenement,
            EvenementJeu::MessageAssistant(_) | EvenementJeu::ConfirmationPoursuite { .. }
        )
    }));
}

#[test]
fn le_scan_e_est_verrouille_au_debut() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    let position = monde.position_trace_active().expect("trace active");
    monde.teleporter_joueur(Vec3::new(position.x, DEMI_HAUTEUR_PERSONNAGE, position.z));
    for _ in 0..3 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }

    assert!(monde.trace_a_portee());
    assert!(!monde.scan_disponible());
    monde.interagir();
    assert!(monde.scan_en_cours().is_none());
}

#[test]
fn le_chat_refuse_une_trace_inconnue() {
    let mut monde = monde_neuf();

    assert!(
        !monde.executer_commande_chat(&CommandeChat::PoursuivreRebelle {
            quete: "poursuite_rebelle".to_owned(),
            trace: "trace_inconnue".to_owned(),
        })
    );
}

#[test]
fn le_chat_est_refuse_pendant_la_capture() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    analyser_trace_courante(&mut monde);
    dialoguer_rebelle(&mut monde, 2);
    analyser_trace_courante(&mut monde);
    dialoguer_rebelle(&mut monde, 2);
    assert!(monde.capture_demandee());
    let cible = monde
        .traces_chat()
        .into_iter()
        .find(|trace| trace.analysee)
        .expect("trace analysée");
    let position = monde.position_joueur();

    assert!(
        !monde.executer_commande_chat(&CommandeChat::PoursuivreRebelle {
            quete: cible.quete,
            trace: cible.trace,
        })
    );
    assert_eq!(monde.position_joueur(), position);
}

#[test]
fn le_message_d_analyse_utilise_les_coordonnees_et_la_direction_reelles() {
    let message = message_localisation_rebelle(Vec3::ZERO, Vec3::new(123.4, 0.0, -2345.6));

    assert_eq!(
        message,
        "Le rebelle a été trouvé aux positions (123, -2346), c'est au nord-est de ta position."
    );
}

#[test]
fn le_chat_analyse_la_trace_active() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    let cible = monde
        .traces_chat()
        .into_iter()
        .find(|trace| !trace.analysee)
        .expect("trace à analyser");

    assert!(matches!(
        monde.commande_chat_courante(),
        Some(CommandeChat::AnalyserTrace { .. })
    ));
    assert!(monde.executer_commande_chat(&CommandeChat::AnalyserTrace {
        quete: cible.quete.clone(),
        trace: cible.trace.clone(),
    }));
    let scan = monde.scan_en_cours().expect("scan assistant démarré");
    assert_eq!(scan.source, SourceScan::Assistant);
    assert!(monde.message_analyse().is_none());
    for _ in 0..170 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert!(monde.scan_en_cours().is_some());
    assert!(
        monde
            .scan_en_cours()
            .expect("scan encore actif avant 3 secondes")
            .progression()
            < 1.0
    );
    for _ in 0..30 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert!(monde.message_analyse().is_some());
    assert!(monde
        .gestionnaire_quetes()
        .trace_analysee(&cible.quete, &cible.trace));
    let position_rebelle = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle présent");
    let message_attendu = message_localisation_rebelle(monde.position_joueur(), position_rebelle);
    let evenements = monde.consommer_evenements();
    let messages: Vec<&str> = evenements
        .iter()
        .filter_map(|evenement| match evenement {
            EvenementJeu::MessageAssistant(texte) => Some(texte.as_str()),
            _ => None,
        })
        .collect();
    assert!(messages.len() >= 4);
    assert_eq!(
        &messages[..4],
        &[
            "Trace de type champ magnétique repéré.",
            "Mesure de la fréquence du champ électromagnétique.",
            "Visualisation de la forme du champ électromagnétique.",
            "Détermination de la nouvelle position la plus probable.",
        ]
    );
    assert_eq!(messages.last().copied(), Some(message_attendu.as_str()));
    assert!(evenements.contains(&EvenementJeu::ConfirmationPoursuite {
        quete: cible.quete.clone(),
        trace: cible.trace.clone(),
    }));
    assert!(matches!(
        monde.commande_chat_courante(),
        Some(CommandeChat::PoursuivreRebelle { .. })
    ));
    assert!(!monde.executer_commande_chat(&CommandeChat::AnalyserTrace {
        quete: cible.quete,
        trace: cible.trace,
    }));
}

#[test]
fn le_chat_lance_la_poursuite_vers_le_rebelle() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    let cible = monde
        .traces_chat()
        .into_iter()
        .find(|trace| !trace.analysee)
        .expect("trace à analyser");
    assert!(monde.executer_commande_chat(&CommandeChat::AnalyserTrace {
        quete: cible.quete.clone(),
        trace: cible.trace.clone(),
    }));
    for _ in 0..200 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    let destination = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle présent");
    let position_avant = monde.position_joueur();

    assert!(
        monde.executer_commande_chat(&CommandeChat::PoursuivreRebelle {
            quete: cible.quete,
            trace: cible.trace,
        })
    );
    assert!(monde.poursuite_active());
    assert_eq!(monde.position_joueur(), position_avant);

    for _ in 0..10 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert!(monde.vitesse_horizontale_joueur().length() > 3.0);
    for _ in 0..20 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    let position = monde.position_joueur();
    let distance = |position: Vec3| {
        Vec3::new(position.x - destination.x, 0.0, position.z - destination.z).length()
    };
    assert!(distance(position) < distance(position_avant));
}

#[test]
fn le_personnage_avance_vers_le_nord() {
    let mut monde = monde_neuf();
    let position_initiale = monde.position_joueur();

    avancer_pendant(&mut monde, 1.0);

    let deplacement = monde.position_joueur() - position_initiale;
    assert!(
        deplacement.z < -1.0,
        "déplacement insuffisant: {deplacement}"
    );
    assert!(deplacement.x.abs() < 0.1);
}

#[test]
fn la_vitesse_horizontale_suit_le_deplacement_reel() {
    let mut monde = monde_neuf();
    avancer_pendant(&mut monde, 0.2);
    assert!(monde.vitesse_horizontale_joueur().z < -1.0);

    monde.mettre_a_jour(DT, &Entrees::default());
    assert!(monde.vitesse_horizontale_joueur().length() < 0.01);
}

#[test]
fn le_personnage_reste_au_sol() {
    let mut monde = monde_neuf();

    avancer_pendant(&mut monde, 2.0);

    assert!(monde.joueur_au_sol());
    assert!(monde.position_joueur().y < 1.5);
}

#[test]
fn la_gravite_fait_tomber_le_personnage_hors_du_sol() {
    let mut monde = monde_neuf();
    monde.teleporter_joueur(glam::Vec3::new(0.0, 5.0, 0.0));

    let entrees = Entrees::default();
    for _ in 0..30 {
        monde.mettre_a_jour(DT, &entrees);
    }
    let y_en_chute = monde.position_joueur().y;
    assert!(
        y_en_chute < 4.0,
        "le personnage doit tomber: y={y_en_chute}"
    );

    for _ in 0..90 {
        monde.mettre_a_jour(DT, &entrees);
    }
    assert!(monde.joueur_au_sol(), "le personnage doit atterrir");
    let y_atterri = monde.position_joueur().y;
    assert!(
        (y_atterri - DEMI_HAUTEUR_PERSONNAGE).abs() < 0.1,
        "le personnage doit reposer sur le sol: y={y_atterri}"
    );
}

#[test]
fn une_pelouse_est_un_capteur_traversable() {
    let scene = scene_prairie().expect("prairie");
    let mut monde = Monde::nouveau(&scene);
    monde.mettre_a_jour(DT, &Entrees::default());
    assert!(
        monde.pelouses_actives()[0],
        "la zone de départ doit être détectée"
    );

    monde.definir_orientation_joueur(std::f32::consts::PI);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    for _ in 0..180 {
        monde.mettre_a_jour(DT, &entrees);
    }

    assert!(
        monde.position_joueur().z < -3.0,
        "le capteur ne doit pas bloquer le passage"
    );
    assert!(
        !monde.pelouses_actives()[0],
        "la zone doit se désactiver après la sortie"
    );
}

#[test]
fn une_pelouse_est_traversable_depuis_l_exterieur() {
    let scene = scene_prairie().expect("prairie");
    let index_zone = scene
        .pelouses
        .iter()
        .position(|zone| zone.centre == Vec3::ZERO)
        .expect("zone centrale");
    let zone = &scene.pelouses[index_zone];
    let mut monde = Monde::nouveau(&scene);
    let depart = Vec3::new(
        zone.centre.x,
        DEMI_HAUTEUR_PERSONNAGE,
        zone.centre.z + zone.dimensions.z * 0.5 + 1.5,
    );
    monde.teleporter_joueur(depart);
    monde.definir_orientation_joueur(std::f32::consts::PI);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };

    for _ in 0..60 {
        monde.mettre_a_jour(DT, &entrees);
    }
    assert!(
        monde.position_joueur().z < zone.centre.z + zone.dimensions.z * 0.5,
        "le joueur doit entrer dans la zone depuis l'extérieur"
    );
    assert!(monde.pelouses_actives()[index_zone]);

    for _ in 0..180 {
        monde.mettre_a_jour(DT, &entrees);
    }
    assert!(monde.position_joueur().z < zone.centre.z - zone.dimensions.z * 0.5);
    assert!(!monde.pelouses_actives()[index_zone]);
}

#[test]
fn le_rebelle_est_detecte_a_portee_et_pas_ailleurs() {
    let scene = scene_embarquee().expect("scène embarquée");
    let position_rebelle = scene
        .interlocuteurs
        .iter()
        .find(|i| i.id == "rebelle_ruelle")
        .expect("rebelle placé")
        .position;
    let mut monde = Monde::nouveau(&scene);

    let a_portee = |monde: &mut Monde, position: glam::Vec3| {
        monde.teleporter_joueur(position);
        for _ in 0..5 {
            monde.mettre_a_jour(DT, &Entrees::default());
        }
        monde.interactif_a_portee() == Some("Rebelle")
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
    let scene = scene_embarquee().expect("scène embarquée");
    let position_rebelle = scene
        .interlocuteurs
        .iter()
        .find(|i| i.id == "rebelle_ruelle")
        .expect("rebelle placé")
        .position;
    let mut monde = Monde::nouveau(&scene);

    monde.teleporter_joueur(position_rebelle + glam::Vec3::Z * 1.0);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    for _ in 0..120 {
        monde.mettre_a_jour(DT, &entrees);
    }

    let ecart = monde.position_joueur() - position_rebelle;
    assert!(
        ecart.length() > 0.6,
        "le personnage ne doit pas traverser le rebelle: écart={ecart}"
    );
}

#[test]
fn le_dialogue_avec_le_pnj_se_deroule() {
    let mut monde = monde_neuf();
    let position_pnj = monde
        .position_interlocuteur("PNJ")
        .expect("PNJ dans la scène");
    monde.teleporter_joueur(position_pnj + Vec3::X * 1.0);
    assert_eq!(monde.interactif_a_portee(), Some("PNJ"));
    assert_eq!(monde.replique_courante(), None);

    monde.interagir();
    assert_eq!(
        monde.replique_courante(),
        Some("Bienvenue dans la ruelle, nouveau.")
    );

    monde.interagir();
    assert_eq!(
        monde.replique_courante(),
        Some("Les néons s'éteignent à l'aube.")
    );

    monde.interagir();
    assert_eq!(
        monde.replique_courante(),
        Some("Je te confie la poursuite du rebelle : aborde-le au nord.")
    );

    monde.interagir();
    assert_eq!(monde.replique_courante(), None, "conversation terminée");
    assert!(monde
        .gestionnaire_quetes()
        .quete_acceptee("poursuite_rebelle"));
}

#[test]
fn s_eloigner_du_pnj_ferme_le_dialogue() {
    let mut monde = monde_neuf();
    let position_pnj = monde
        .position_interlocuteur("PNJ")
        .expect("PNJ dans la scène");
    monde.teleporter_joueur(position_pnj + Vec3::X * 1.0);
    monde.interagir();
    assert!(monde.replique_courante().is_some());

    monde.teleporter_joueur(position_pnj + Vec3::X * 4.0);
    monde.mettre_a_jour(DT, &Entrees::default());
    assert_eq!(
        monde.replique_courante(),
        None,
        "dialogue fermé hors portée"
    );
}

#[test]
fn interagir_hors_portee_ne_commence_rien() {
    let mut monde = monde_neuf();
    monde.interagir();
    assert_eq!(monde.replique_courante(), None);
}

#[test]
fn le_rebelle_est_verrouille_sans_quete() {
    let mut monde = monde_neuf();
    let position_rebelle = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle dans la scène");
    monde.teleporter_joueur(position_rebelle + Vec3::X);

    monde.interagir();
    assert_eq!(monde.replique_courante(), Some("Parle d'abord au PNJ."));
    monde.interagir();
    assert!(!monde
        .gestionnaire_quetes()
        .quete_acceptee("poursuite_rebelle"));
    assert_eq!(
        monde.position_interlocuteur("Rebelle"),
        Some(position_rebelle)
    );
}

#[test]
fn le_rebelle_dialogue_aussi() {
    let mut monde = monde_neuf();
    accepter_quete_pnj(&mut monde);
    let position_rebelle = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle dans la scène");
    monde.teleporter_joueur(position_rebelle + Vec3::X * 1.0);

    monde.interagir();
    assert_eq!(
        monde.replique_courante(),
        Some("Tu veux du travail ? Reste à ma portée.")
    );
    assert_eq!(monde.interlocuteur_courant(), Some("Rebelle"));
}

#[test]
fn les_traces_intercalent_les_deplacements_puis_la_capture() {
    let mut monde = monde_neuf();
    let position_initiale = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle initial");

    dialoguer_rebelle(&mut monde, 3);
    let position_etape_1 = monde
        .position_interlocuteur("Rebelle")
        .expect("première étape");
    assert_ne!(position_etape_1, position_initiale);
    assert!(!monde.capture_demandee());

    analyser_trace_courante(&mut monde);
    dialoguer_rebelle(&mut monde, 2);
    let position_etape_2 = monde
        .position_interlocuteur("Rebelle")
        .expect("deuxième étape");
    assert_ne!(position_etape_2, position_etape_1);
    assert!(!monde.capture_demandee());

    analyser_trace_courante(&mut monde);
    dialoguer_rebelle(&mut monde, 2);
    assert!(monde.capture_demandee());
    assert!(monde
        .consommer_evenements()
        .contains(&EvenementJeu::CaptureDemandee));
}

#[test]
fn le_rebelle_est_bloque_sans_analyse_de_trace() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    let position = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle après sa première fuite");
    monde.teleporter_joueur(position + Vec3::new(1.0, DEMI_HAUTEUR_PERSONNAGE, 0.0));
    for _ in 0..3 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }

    assert_eq!(monde.interactif_a_portee(), None);
    assert!(!monde
        .objectifs_quietes()
        .iter()
        .any(|objectif| objectif.quete == "poursuite_rebelle"));
    monde.interagir();
    assert_eq!(monde.replique_courante(), None);
    assert_eq!(
        monde.position_interlocuteur("Rebelle"),
        Some(position),
        "le rebelle ne doit pas avancer sans analyse"
    );
    assert!(!monde.capture_demandee());
}

#[test]
fn le_collider_du_rebelle_suit_sa_sequence() {
    let mut monde = monde_neuf();
    dialoguer_rebelle(&mut monde, 3);
    let position_rebelle = monde
        .position_interlocuteur("Rebelle")
        .expect("rebelle après son premier déplacement");
    monde.teleporter_joueur(position_rebelle + Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 1.0));
    monde.definir_orientation_joueur(std::f32::consts::PI);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    for _ in 0..90 {
        monde.mettre_a_jour(DT, &entrees);
    }

    let ecart = monde.position_joueur() - position_rebelle;
    let distance_horizontale = Vec3::new(ecart.x, 0.0, ecart.z).length();
    assert!(
        distance_horizontale > 0.5,
        "le collider doit bloquer le joueur à la nouvelle position: {distance_horizontale}"
    );
}

#[test]
fn les_pieds_du_modele_joueur_touchent_le_sol() {
    let mut monde = monde_neuf();
    avancer_pendant(&mut monde, 2.0);
    assert!(monde.joueur_au_sol());
    // Origine du modèle = ses pieds (bounds mondiaux du Punk : min y ≈ 0).
    let origine_modele = monde.position_joueur().y - DEMI_HAUTEUR_PERSONNAGE;
    assert!(
        origine_modele.abs() < 0.05,
        "les pieds du joueur sont à {origine_modele} m du sol"
    );
}

#[test]
fn le_pnj_est_pose_au_sol() {
    let monde = monde_neuf();
    let position_pnj = monde
        .position_interlocuteur("PNJ")
        .expect("PNJ dans la scène");
    // Le modèle du PNJ a ses pieds à y=0 dans son origine (bounds mondiaux).
    assert_eq!(
        position_pnj.y, 0.0,
        "le PNJ doit être positionné au sol dans la scène RON"
    );
}

#[test]
fn le_trottoir_ne_souleve_pas_le_personnage() {
    let mut monde = monde_neuf();
    monde.teleporter_joueur(Vec3::new(3.6, 1.2, 3.5));
    for _ in 0..120 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    assert!(
        monde.position_joueur().y < DEMI_HAUTEUR_PERSONNAGE + 0.1,
        "le trottoir ne doit pas avoir de collider"
    );
}

#[test]
fn la_poussee_contre_un_mur_annule_la_vitesse_horizontale() {
    let mut monde = monde_neuf();
    monde.teleporter_joueur(Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, -9.5));
    monde.definir_orientation_joueur(std::f32::consts::PI);
    let entrees = Entrees {
        avancer: true,
        ..Default::default()
    };
    for _ in 0..180 {
        monde.mettre_a_jour(DT, &entrees);
    }

    let position = monde.position_joueur();
    assert!(position.z < -10.0, "le joueur doit atteindre le mur");
    assert!(position.z > -10.6, "le joueur ne doit pas traverser le mur");
    assert!(
        monde.vitesse_horizontale_joueur().length() < 0.05,
        "la vitesse horizontale doit être quasi nulle contre le mur"
    );
}

#[test]
fn les_extremites_de_rue_sont_bloquees() {
    let mut monde = monde_neuf();
    for (depart, azimut, sens) in [
        (Vec3::new(0.0, 1.0, 9.5), std::f32::consts::PI, 1.0),
        (Vec3::new(0.0, 1.0, -9.5), 0.0, -1.0),
        (Vec3::new(10.5, 1.0, 9.5), std::f32::consts::PI, 1.0),
    ] {
        monde.teleporter_joueur(depart);
        monde.definir_orientation_joueur(azimut + std::f32::consts::PI);
        let entrees = Entrees {
            avancer: true,
            ..Default::default()
        };
        for _ in 0..120 {
            monde.mettre_a_jour(DT, &entrees);
        }
        let position = monde.position_joueur();
        assert!(
            sens * position.z > sens * depart.z,
            "le joueur devrait avancer vers la fin de rue"
        );
        assert!(
            sens * position.z < 10.5,
            "la collision invisible doit bloquer le joueur: z={}",
            position.z
        );
    }
}

#[test]
fn les_matte_paintings_lateraux_sont_bloques() {
    let mut monde = monde_neuf();
    for (depart, azimut, sens) in [
        (
            Vec3::new(-10.5, 1.0, 2.0),
            std::f32::consts::FRAC_PI_2,
            -1.0,
        ),
        (Vec3::new(10.5, 1.0, 2.0), -std::f32::consts::FRAC_PI_2, 1.0),
    ] {
        monde.teleporter_joueur(depart);
        monde.definir_orientation_joueur(azimut + std::f32::consts::PI);
        let entrees = Entrees {
            avancer: true,
            ..Default::default()
        };
        for _ in 0..120 {
            monde.mettre_a_jour(DT, &entrees);
        }
        let position = monde.position_joueur();
        assert!(
            sens * position.x > sens * depart.x,
            "le joueur devrait avancer vers le matte painting"
        );
        assert!(
            sens * position.x < 11.5,
            "le matte painting latéral doit bloquer le joueur: x={}",
            position.x
        );
    }
}

#[test]
fn a_d_tournent_sur_place_sans_deplacement() {
    let mut monde = monde_neuf();
    let position_initiale = monde.position_joueur();
    let orientation_initiale = monde.orientation_joueur();
    let entrees = Entrees {
        gauche: true,
        ..Default::default()
    };

    for _ in 0..30 {
        monde.mettre_a_jour(DT, &entrees);
    }

    let position = monde.position_joueur();
    assert!((position.x - position_initiale.x).abs() < 0.01);
    assert!((position.z - position_initiale.z).abs() < 0.01);
    assert!((monde.orientation_joueur() - orientation_initiale).abs() > 0.5);
}

#[test]
fn avancer_suit_l_orientation_du_personnage() {
    let mut monde = monde_neuf();
    monde.definir_orientation_joueur(0.0);
    let position_initiale = monde.position_joueur();

    avancer_pendant(&mut monde, 0.5);

    let position = monde.position_joueur();
    assert!(position.z > position_initiale.z + 0.5);
    assert!(position.x.abs() < 0.1);
}

#[test]
fn le_double_appui_gauche_active_le_deplacement_lateral() {
    let mut monde = monde_neuf();
    let position_initiale = monde.position_joueur();
    let entrees_gauche = Entrees {
        gauche: true,
        ..Default::default()
    };

    for _ in 0..3 {
        monde.mettre_a_jour(DT, &entrees_gauche);
    }
    for _ in 0..6 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    let orientation_apres_premier_appui = monde.orientation_joueur();

    for _ in 0..30 {
        monde.mettre_a_jour(DT, &entrees_gauche);
    }

    let position = monde.position_joueur();
    assert!(position.x < position_initiale.x - 0.2);
    assert!(
        (monde.orientation_joueur() - orientation_apres_premier_appui).abs() < 0.01,
        "le strafing ne doit pas faire tourner le personnage"
    );
}

fn monde_prairie() -> Monde {
    let scene = scene_prairie().expect("prairie");
    Monde::nouveau(&scene)
}

fn accepter_quete_assistant(monde: &mut Monde) {
    let position = monde.position_interlocuteur("PNJ").expect("PNJ prairie");
    monde.teleporter_joueur(position + Vec3::X);
    for _ in 0..5 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    for _ in 0..4 {
        monde.interagir();
    }
    assert!(monde
        .gestionnaire_quetes()
        .quete_acceptee("assistant_autonome"));
}

fn teleporter_pres_objet(monde: &mut Monde, position: Vec3) {
    monde.teleporter_joueur(Vec3::new(position.x, DEMI_HAUTEUR_PERSONNAGE, position.z));
    for _ in 0..3 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
}

fn ramasser_tous_les_objets(monde: &mut Monde) {
    let scene = scene_prairie().expect("prairie");
    for objet in &scene.objets_quete {
        teleporter_pres_objet(monde, objet.position);
        assert!(
            monde.objet_a_portee(),
            "objet à portée: {:?}",
            objet.position
        );
        monde.interagir();
    }
    assert_eq!(
        monde
            .gestionnaire_quetes()
            .progression("assistant_autonome"),
        Some((10, 10))
    );
}

#[test]
fn les_objets_ne_sont_pas_ramassables_avant_acceptation() {
    let scene = scene_prairie().expect("prairie");
    let mut monde = Monde::nouveau(&scene);
    teleporter_pres_objet(&mut monde, scene.objets_quete[0].position);

    assert!(!monde.objet_a_portee());
    monde.interagir();
    assert_eq!(
        monde
            .gestionnaire_quetes()
            .progression("assistant_autonome"),
        Some((0, 10))
    );

    accepter_quete_assistant(&mut monde);
    teleporter_pres_objet(&mut monde, scene.objets_quete[0].position);
    assert!(monde.objet_a_portee());
    monde.interagir();
    assert_eq!(
        monde
            .gestionnaire_quetes()
            .progression("assistant_autonome"),
        Some((1, 10))
    );
    monde.interagir();
    assert_eq!(
        monde
            .gestionnaire_quetes()
            .progression("assistant_autonome"),
        Some((1, 10)),
        "un objet ne peut pas être ramassé deux fois"
    );
}

#[test]
fn la_quete_assistant_se_valide_apres_dix_objets() {
    let mut monde = monde_prairie();
    accepter_quete_assistant(&mut monde);
    assert_eq!(
        monde.gestionnaire_quetes().progression_active(),
        Some((0, 10))
    );

    let position_pnj = monde.position_interlocuteur("PNJ").expect("PNJ prairie");
    monde.teleporter_joueur(position_pnj + Vec3::X);
    for _ in 0..5 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    for _ in 0..3 {
        monde.interagir();
    }
    assert!(
        !monde.fin_demandee(),
        "la validation est refusée avant la collecte"
    );
    assert!(!monde
        .gestionnaire_quetes()
        .quete_terminee("assistant_autonome"));

    ramasser_tous_les_objets(&mut monde);
    assert_eq!(
        monde.gestionnaire_quetes().progression_active(),
        Some((10, 10))
    );

    let position_pnj = monde.position_interlocuteur("PNJ").expect("PNJ prairie");
    monde.teleporter_joueur(position_pnj + Vec3::X);
    for _ in 0..5 {
        monde.mettre_a_jour(DT, &Entrees::default());
    }
    monde.interagir();
    assert_eq!(
        monde.replique_courante(),
        Some("Tu as tout ! L'assistant autonome peut être reconstitué.")
    );
    monde.interagir();
    monde.interagir();

    assert!(monde.fin_demandee(), "l'écran de fin doit être demandé");
    assert!(monde
        .gestionnaire_quetes()
        .quete_terminee("assistant_autonome"));
    assert_eq!(monde.gestionnaire_quetes().progression_active(), None);
    assert_eq!(
        monde.inventaire().objets(),
        vec![("assistant_autonome".to_owned(), 10)]
    );
    assert_eq!(monde.inventaire().solde(Monnaie::Graine), 100);
    assert_eq!(monde.inventaire().solde(Monnaie::Kryptocoin), 0);
    let evenements = monde.consommer_evenements();
    assert!(evenements.contains(&EvenementJeu::QueteAcceptee(
        "assistant_autonome".to_owned()
    )));
    assert!(evenements.contains(&EvenementJeu::ObjetRamasse {
        quete: "assistant_autonome".to_owned(),
        index: 0,
    }));
    assert!(evenements.contains(&EvenementJeu::QueteTerminee(
        "assistant_autonome".to_owned()
    )));
    assert!(evenements.contains(&EvenementJeu::FinDemandee));
}

#[test]
fn les_etats_persistent_entre_les_scenes() {
    let scene = scene_embarquee().expect("scène cyberpunk");
    let mut monde = Monde::nouveau(&scene);
    accepter_quete_pnj(&mut monde);

    let quetes = monde.into_gestionnaire_quetes();
    let prairie = scene_prairie().expect("prairie");
    let monde = Monde::nouveau_avec_gestionnaire(&prairie, quetes);

    assert!(monde
        .gestionnaire_quetes()
        .quete_acceptee("poursuite_rebelle"));
    assert!(!monde
        .gestionnaire_quetes()
        .quete_acceptee("assistant_autonome"));
}

#[test]
fn les_objectifs_suivent_letat_des_quetes() {
    let scene = scene_embarquee().expect("scène cyberpunk");
    let mut monde = Monde::nouveau(&scene);
    assert!(monde.objectifs_quietes().is_empty());

    accepter_quete_pnj(&mut monde);
    let objectifs = monde.objectifs_quietes();
    assert_eq!(objectifs.len(), 1);
    assert!(!objectifs[0].terminee);
    assert_eq!(objectifs[0].position, Vec3::new(-1.2, 0.0, -3.5));

    let mut prairie = monde_prairie();
    accepter_quete_assistant(&mut prairie);
    let objectifs = prairie.objectifs_quietes();
    assert_eq!(objectifs.len(), 10);
    assert!(objectifs.iter().all(|objectif| {
        !objectif.terminee && objectif.quete == "assistant_autonome" && objectif.cible_au_sol
    }));

    ramasser_tous_les_objets(&mut prairie);
    let objectif = prairie
        .objectifs_quietes()
        .into_iter()
        .find(|objectif| objectif.quete == "assistant_autonome")
        .expect("objectif de validation");
    assert_eq!(
        objectif.position,
        prairie.position_interlocuteur("PNJ").expect("PNJ prairie")
    );
    assert!(!objectif.cible_au_sol);
}

#[test]
fn l_inventaire_persiste_entre_les_scenes() {
    let mut monde = monde_prairie();
    accepter_quete_assistant(&mut monde);
    let scene = scene_prairie().expect("prairie");
    teleporter_pres_objet(&mut monde, scene.objets_quete[0].position);
    monde.interagir();

    let (quetes, inventaire, interlocuteurs) = monde.into_gestionnaires();
    let cyberpunk = scene_embarquee().expect("scène cyberpunk");
    let monde = Monde::nouveau_avec_gestionnaires(&cyberpunk, quetes, inventaire, interlocuteurs);

    assert_eq!(
        monde.inventaire().objets(),
        vec![("assistant_autonome".to_owned(), 1)]
    );
}

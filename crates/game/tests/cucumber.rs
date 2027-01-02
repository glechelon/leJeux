use cucumber::{given, then, when, World};
use game::simulation::{CommandeChat, Entrees, Monde};

const DT: f32 = 1.0 / 60.0;

#[derive(Default, World)]
#[world(init = MondeJeu::nouveau)]
pub struct MondeJeu {
    monde: Option<Monde>,
    position_avant_relache: Option<glam::Vec3>,
    position_rebelle_reference: Option<glam::Vec3>,
    position_avant_controle: Option<glam::Vec3>,
    orientation_avant_controle: Option<f32>,
    prairie: bool,
}

impl std::fmt::Debug for MondeJeu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MondeJeu")
            .field("monde_instancie", &self.monde.is_some())
            .finish()
    }
}

impl MondeJeu {
    fn nouveau() -> Self {
        Self::default()
    }

    fn monde(&mut self) -> &mut Monde {
        let prairie = self.prairie;
        self.monde.get_or_insert_with(|| {
            use game::simulation::schema::SceneDonnees;
            let palette = game::palette::Palette::analyser(game::palette::Palette::embarquee())
                .expect("palette embarquée");
            let texte = if prairie {
                SceneDonnees::prairie_embarquee()
            } else {
                SceneDonnees::embarquee()
            };
            let scene = SceneDonnees::analyser(texte, &palette).expect("scène embarquée");
            Monde::nouveau(&scene)
        })
    }

    fn simuler(&mut self, secondes: f32, entrees: Entrees) {
        let nombre_frames = (secondes / DT) as u32;
        for _ in 0..nombre_frames {
            self.monde().mettre_a_jour(DT, &entrees);
        }
    }

    fn memoriser_position(&mut self) {
        let position = self.monde().position_joueur();
        self.position_avant_controle = Some(position);
    }

    fn memoriser_orientation(&mut self) {
        let orientation = self.monde().orientation_joueur();
        self.orientation_avant_controle = Some(orientation);
    }
}

#[given("un personnage dans la prairie")]
fn personnage_dans_la_prairie(monde_jeu: &mut MondeJeu) {
    monde_jeu.prairie = true;
}

#[given("un personnage au point de départ")]
fn personnage_au_depart(monde_jeu: &mut MondeJeu) {
    let position_rebelle = monde_jeu.monde().position_interlocuteur("Rebelle");
    monde_jeu.position_rebelle_reference = position_rebelle;
}

#[when(regex = r"il maintient la touche avancer pendant (\d+(?:\.\d+)?) secondes?")]
fn maintient_avancer(monde_jeu: &mut MondeJeu, secondes: f32) {
    let entrees = Entrees {
        avancer: true,
        ..Entrees::default()
    };
    monde_jeu.simuler(secondes, entrees);
}

#[when(regex = r"il maintient la touche gauche pendant (\d+(?:\.\d+)?) secondes?")]
fn maintient_gauche(monde_jeu: &mut MondeJeu, secondes: f32) {
    monde_jeu.memoriser_position();
    monde_jeu.memoriser_orientation();
    let entrees = Entrees {
        gauche: true,
        ..Entrees::default()
    };
    monde_jeu.simuler(secondes, entrees);
}

#[when("il fait un double appui à gauche")]
fn double_appui_gauche(monde_jeu: &mut MondeJeu) {
    monde_jeu.memoriser_position();
    let entrees = Entrees {
        gauche: true,
        ..Entrees::default()
    };
    monde_jeu.simuler(0.05, entrees);
    monde_jeu.simuler(0.1, Entrees::default());
    monde_jeu.memoriser_orientation();
    monde_jeu.simuler(0.5, entrees);
}

#[when(regex = r"il relâche toutes les touches pendant (\d+(?:\.\d+)?) secondes?")]
fn relache_toutes_les_touches(monde_jeu: &mut MondeJeu, secondes: f32) {
    let position = monde_jeu.monde().position_joueur();
    monde_jeu.position_avant_relache = Some(position);
    monde_jeu.simuler(secondes, Entrees::default());
}

#[then(regex = r"il s'est déplacé d'au moins (\d+(?:\.\d+)?) mètre vers le nord")]
fn deplace_vers_le_nord(monde_jeu: &mut MondeJeu, metres: f32) {
    let position = monde_jeu.monde().position_joueur();
    assert!(
        position.z < -metres,
        "déplacement nord insuffisant: {position:?}"
    );
    assert!(
        position.x.abs() < 0.1,
        "dérive latérale inattendue: {position:?}"
    );
}

#[then("il reste au sol")]
fn reste_au_sol(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().joueur_au_sol(),
        "le personnage devrait être au sol"
    );
}

#[then("il s'est arrêté avant la fin de la rue")]
fn arrete_avant_la_fin_de_rue(monde_jeu: &mut MondeJeu) {
    let position = monde_jeu.monde().position_joueur();
    assert!(
        position.z > -10.5,
        "le personnage a dépassé la collision de fin de rue: {}",
        position.z
    );
    assert!(
        position.z < -9.0,
        "le personnage n'a pas assez avancé: {}",
        position.z
    );
}

#[then("il ne bouge presque plus")]
fn ne_bouge_presque_plus(monde_jeu: &mut MondeJeu) {
    let position_avant = monde_jeu
        .position_avant_relache
        .expect("position avant relâchement");
    let position = monde_jeu.monde().position_joueur();
    let glissement = (position - position_avant).length();
    assert!(
        glissement < 0.1,
        "le personnage glisse encore: {glissement} m"
    );
}

#[then("il a tourné sur place")]
fn tourne_sur_place(monde_jeu: &mut MondeJeu) {
    let orientation_avant = monde_jeu
        .orientation_avant_controle
        .expect("orientation avant rotation");
    let position_avant = monde_jeu
        .position_avant_controle
        .expect("position avant rotation");
    let orientation = monde_jeu.monde().orientation_joueur();
    let position = monde_jeu.monde().position_joueur();
    assert!((orientation - orientation_avant).abs() > 0.1);
    assert!((position.x - position_avant.x).abs() < 0.1);
    assert!((position.z - position_avant.z).abs() < 0.1);
}

#[then("il s'est déplacé latéralement sans tourner")]
fn se_deplace_lateralement_sans_tourner(monde_jeu: &mut MondeJeu) {
    let orientation_avant = monde_jeu
        .orientation_avant_controle
        .expect("orientation avant déplacement latéral");
    let position_avant = monde_jeu
        .position_avant_controle
        .expect("position avant déplacement latéral");
    let orientation = monde_jeu.monde().orientation_joueur();
    let position = monde_jeu.monde().position_joueur();
    assert!(position.x < position_avant.x - 0.1);
    assert!((orientation - orientation_avant).abs() < 0.01);
}

#[when("il se téléporte à côté du rebelle")]
fn teleporte_pres_du_rebelle(monde_jeu: &mut MondeJeu) {
    let position_rebelle = monde_jeu
        .monde()
        .position_interlocuteur("Rebelle")
        .expect("le rebelle est placé dans la scène");
    monde_jeu
        .monde()
        .teleporter_joueur(position_rebelle + glam::Vec3::X * 1.0);
    monde_jeu.simuler(0.1, Entrees::default());
}

#[when("il se téléporte à la trace active")]
fn teleporte_a_la_trace_active(monde_jeu: &mut MondeJeu) {
    let position = monde_jeu
        .monde()
        .position_trace_active()
        .expect("une trace active est disponible");
    monde_jeu
        .monde()
        .teleporter_joueur(glam::Vec3::new(position.x, 0.6, position.z));
    monde_jeu.simuler(0.1, Entrees::default());
}

#[when("il débloque le scan E pour le test")]
fn debloquer_scan_pour_test(monde_jeu: &mut MondeJeu) {
    monde_jeu.monde().debloquer_scan();
}

#[when("il analyse la trace active avec le chat")]
fn analyser_trace_active_avec_chat(monde_jeu: &mut MondeJeu) {
    let (quete, trace) = {
        let monde = monde_jeu.monde();
        let position_active = monde
            .position_trace_active()
            .expect("une trace active est disponible");
        let trace = monde
            .traces_chat()
            .into_iter()
            .find(|trace| !trace.analysee && trace.position == position_active)
            .expect("la trace active est disponible dans le chat");
        (trace.quete, trace.trace)
    };
    assert!(monde_jeu
        .monde()
        .executer_commande_chat(&CommandeChat::AnalyserTrace { quete, trace }));
}

#[when("il lance la poursuite avec le chat")]
fn lancer_poursuite_avec_chat(monde_jeu: &mut MondeJeu) {
    let (quete, trace) = {
        let monde = monde_jeu.monde();
        let trace = monde
            .traces_chat()
            .into_iter()
            .find(|trace| trace.analysee)
            .expect("une position révélée est disponible");
        (trace.quete, trace.trace)
    };
    assert!(monde_jeu
        .monde()
        .executer_commande_chat(&CommandeChat::PoursuivreRebelle { quete, trace }));
}

#[then("la poursuite automatique est active")]
fn poursuite_automatique_active(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().poursuite_active(),
        "le pilote automatique devrait être actif"
    );
}

#[when("il laisse le pilote automatique arriver au rebelle")]
fn laisse_pilote_automatique_arriver(monde_jeu: &mut MondeJeu) {
    for _ in 0..(15.0 / DT) as usize {
        monde_jeu.simuler(DT, Entrees::default());
        if monde_jeu.monde().interactif_a_portee() == Some("Rebelle") {
            return;
        }
    }
    panic!("le pilote automatique n'a pas amen le joueur à portée du rebelle");
}

#[when(regex = r"il maintient E pendant (\d+(?:\.\d+)?) secondes?")]
fn maintient_e_pendant(monde_jeu: &mut MondeJeu, secondes: f32) {
    monde_jeu.simuler(
        secondes,
        Entrees {
            interagir_maintenu: true,
            ..Default::default()
        },
    );
}

#[when(regex = r"il attend (\d+(?:\.\d+)?) secondes?")]
fn attend(monde_jeu: &mut MondeJeu, secondes: f32) {
    monde_jeu.simuler(secondes, Entrees::default());
}

#[when("il s'éloigne du rebelle")]
fn eloigne_du_rebelle(monde_jeu: &mut MondeJeu) {
    let position_rebelle = monde_jeu
        .monde()
        .position_interlocuteur("Rebelle")
        .expect("le rebelle est placé dans la scène");
    monde_jeu
        .monde()
        .teleporter_joueur(position_rebelle + glam::Vec3::X * 3.0);
    monde_jeu.simuler(0.1, Entrees::default());
}

#[then("le rebelle est à portée de conversation")]
fn rebelle_a_portee(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu.monde().interactif_a_portee(),
        Some("Rebelle"),
        "le rebelle devrait être à portée de conversation"
    );
}

#[then("le rebelle n'est plus à portée de conversation")]
fn rebelle_plus_a_portee(monde_jeu: &mut MondeJeu) {
    assert_ne!(
        monde_jeu.monde().interactif_a_portee(),
        Some("Rebelle"),
        "le rebelle ne devrait plus être à portée"
    );
}

fn verifier_deplacement_rebelle(monde_jeu: &mut MondeJeu) {
    let position = monde_jeu
        .monde()
        .position_interlocuteur("Rebelle")
        .expect("rebelle présent");
    let reference = monde_jeu.position_rebelle_reference.replace(position);
    assert_ne!(
        reference,
        Some(position),
        "le rebelle devrait avoir changé de position"
    );
}

#[then("le rebelle s'est déplacé")]
fn rebelle_s_est_deplace(monde_jeu: &mut MondeJeu) {
    verifier_deplacement_rebelle(monde_jeu);
}

#[then("le rebelle s'est encore déplacé")]
fn rebelle_s_est_encore_deplace(monde_jeu: &mut MondeJeu) {
    verifier_deplacement_rebelle(monde_jeu);
}

#[then("le joueur est capturé")]
fn capture_du_joueur(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().capture_demandee(),
        "la capture devrait être déclenchée"
    );
}

#[then("la position du rebelle est révélée")]
fn position_rebelle_revelee(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().message_analyse().is_some(),
        "l analyse de la trace devrait révéler la position"
    );
}

#[then("aucun scan n'est démarré")]
fn aucun_scan_demarre(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().scan_en_cours().is_none(),
        "le scan E devrait être verrouillé au début"
    );
}

#[when("il accepte la quête du PNJ de la prairie")]
fn accepter_quete_du_pnj_prairie(monde_jeu: &mut MondeJeu) {
    teleporte_pres_du_pnj(monde_jeu);
    appuyer_sur_e(monde_jeu, 4);
}

#[when("il ramasse tous les composants")]
fn ramasse_tous_les_composants(monde_jeu: &mut MondeJeu) {
    use game::simulation::schema::SceneDonnees;

    let palette = game::palette::Palette::analyser(game::palette::Palette::embarquee())
        .expect("palette embarquée");
    let scene = SceneDonnees::analyser(SceneDonnees::prairie_embarquee(), &palette)
        .expect("prairie embarquée");
    for objet in &scene.objets_quete {
        monde_jeu.monde().teleporter_joueur(glam::Vec3::new(
            objet.position.x,
            0.6,
            objet.position.z,
        ));
        monde_jeu.simuler(0.1, Entrees::default());
        appuyer_sur_e(monde_jeu, 1);
    }
}

#[when("il accepte la quête du PNJ")]
fn accepter_quete_du_pnj(monde_jeu: &mut MondeJeu) {
    teleporte_pres_du_pnj(monde_jeu);
    appuyer_sur_e(monde_jeu, 4);
}

#[when("il se téléporte à côté du PNJ")]
fn teleporte_pres_du_pnj(monde_jeu: &mut MondeJeu) {
    let position_pnj = monde_jeu
        .monde()
        .position_interlocuteur("PNJ")
        .expect("le PNJ est placé dans la scène");
    monde_jeu
        .monde()
        .teleporter_joueur(position_pnj + glam::Vec3::X * 1.0);
    monde_jeu.simuler(0.1, Entrees::default());
}

fn appuyer_sur_e(monde_jeu: &mut MondeJeu, fois: u32) {
    for _ in 0..fois {
        monde_jeu.monde().interagir();
    }
}

#[when("il appuie sur E")]
fn appuie_sur_e(monde_jeu: &mut MondeJeu) {
    appuyer_sur_e(monde_jeu, 1);
}

#[when(regex = r"il appuie sur E (\d+) fois")]
fn appuie_sur_e_fois(monde_jeu: &mut MondeJeu, fois: u32) {
    appuyer_sur_e(monde_jeu, fois);
}

#[when("il s'éloigne du PNJ")]
fn eloigne_du_pnj(monde_jeu: &mut MondeJeu) {
    let position_pnj = monde_jeu
        .monde()
        .position_interlocuteur("PNJ")
        .expect("le PNJ est placé dans la scène");
    monde_jeu
        .monde()
        .teleporter_joueur(position_pnj + glam::Vec3::X * 3.0);
    monde_jeu.simuler(0.1, Entrees::default());
}

#[then("le PNJ est à portée de conversation")]
fn pnj_a_portee(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu.monde().interactif_a_portee(),
        Some("PNJ"),
        "le PNJ devrait être à portée de conversation"
    );
}

#[then(regex = r"la réplique « ([^»]+) » s'affiche")]
fn replique_s_affiche(monde_jeu: &mut MondeJeu, attendue: String) {
    assert_eq!(
        monde_jeu.monde().replique_courante(),
        Some(attendue.as_str()),
        "réplique inattendue"
    );
}

#[then("la quête de l'assistant est acceptée")]
fn quete_de_lassistant_acceptee(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu
            .monde()
            .gestionnaire_quetes()
            .quete_acceptee("assistant_autonome"),
        "la quête de l'assistant devrait être acceptée"
    );
}

#[then("les 10 composants sont ramassés")]
fn dix_composants_sont_ramasses(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu
            .monde()
            .gestionnaire_quetes()
            .progression("assistant_autonome"),
        Some((10, 10))
    );
}

#[then("l'écran de fin est affiché")]
fn ecran_de_fin_est_affiche(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu.monde().fin_demandee(),
        "l'écran de fin devrait être demandé"
    );
}

#[then("la quête du rebelle est acceptée")]
fn quete_du_rebelle_acceptee(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu
            .monde()
            .gestionnaire_quetes()
            .quete_acceptee("poursuite_rebelle"),
        "la quête devrait être acceptée"
    );
}

#[then("aucune réplique ne s'affiche")]
fn aucune_replique_ne_s_affiche(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu.monde().replique_courante(),
        None,
        "aucune réplique ne devrait être affichée"
    );
}

#[then("la quête du rebelle est terminée")]
fn quete_du_rebelle_terminee(monde_jeu: &mut MondeJeu) {
    assert!(
        monde_jeu
            .monde()
            .gestionnaire_quetes()
            .quete_terminee("poursuite_rebelle"),
        "la poursuite devrait être terminée à la capture"
    );
}

#[then("le joueur possède 100 Kryptocoins")]
fn joueur_possede_cent_kryptocoins(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu
            .monde()
            .inventaire()
            .solde(game::simulation::inventaire::Monnaie::Kryptocoin),
        100
    );
}

#[then("le joueur possède 100 égalíGraines")]
fn joueur_possede_cent_egaligraines(monde_jeu: &mut MondeJeu) {
    assert_eq!(
        monde_jeu
            .monde()
            .inventaire()
            .solde(game::simulation::inventaire::Monnaie::Graine),
        100
    );
}

#[tokio::main]
async fn main() {
    MondeJeu::cucumber().run_and_exit("tests/features").await;
}

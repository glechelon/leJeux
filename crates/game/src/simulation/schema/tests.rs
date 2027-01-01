//! Tests du schéma de scène embarquée.

use super::*;
use crate::palette::Palette;
use crate::simulation::gestions::{GestionnaireQuetes, QuetesDonnees, TypeQuete};
use crate::simulation::interlocuteurs::GestionnaireInterlocuteurs;

fn analyser_scene(texte: &str) -> anyhow::Result<SceneDonnees> {
    let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
    SceneDonnees::analyser(texte, &palette)
}

fn interlocuteurs_embarques() -> GestionnaireInterlocuteurs {
    GestionnaireInterlocuteurs::embarquees().expect("interlocuteurs embarqués")
}

#[test]
fn les_scenes_reelles_chargent_les_definitions() {
    let palette = Palette::charger().expect("palette réelle");
    SceneDonnees::charger(&palette).expect("scène cyberpunk réelle");
    SceneDonnees::charger_depuis(CHEMIN_PRAIRIE, &palette).expect("prairie réelle");

    let definitions = GestionnaireQuetes::charger().expect("RON des quêtes réelle");
    assert!(definitions.definition("poursuite_rebelle").is_some());
    assert!(definitions.definition("assistant_autonome").is_some());
    let interlocuteurs =
        GestionnaireInterlocuteurs::charger().expect("RON des interlocuteurs réelle");
    assert!(interlocuteurs.definition("pnj_ruelle").is_some());
    assert!(interlocuteurs.definition("pnj_prairie").is_some());
    assert!(interlocuteurs.definition("rebelle_ruelle").is_some());
}

#[test]
fn la_scene_embarquee_est_valide() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert!(scene.boites.len() >= 8, "ruelle peuplée");
    assert!(!scene.modeles.is_empty(), "au moins un modèle glTF placé");
    assert!(
        scene
            .interlocuteurs
            .iter()
            .any(|i| i.id == "rebelle_ruelle"),
        "le rebelle du scénario est placé"
    );
}

#[test]
fn les_deux_traces_sont_placees_aux_anciennes_positions_du_rebelle() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert_eq!(scene.traces_poursuite.len(), 2);
    assert_eq!(scene.traces_poursuite[0].id, "trace_rebelle_1");
    assert_eq!(
        scene.traces_poursuite[0].position,
        Vec3::new(-1.2, 0.0, -3.5)
    );
    assert_eq!(scene.traces_poursuite[1].id, "trace_rebelle_2");
    assert_eq!(
        scene.traces_poursuite[1].position,
        Vec3::new(2.5, 0.0, -6.5)
    );
    assert!(scene
        .traces_poursuite
        .iter()
        .all(|trace| trace.nombre_particules > 0 && trace.rayon_scan > 0.0));
}

#[test]
fn la_nuit_et_les_devantures_sont_declarees() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert!(!scene.ambiance.jour, "la ruelle reste nocturne");
    assert!(scene.ambiance.ambiant.x < 0.2, "ambiance nocturne sombre");
    assert!(scene.devantures.len() >= 3, "trois devantures au minimum");
    assert!(
        scene
            .devantures
            .iter()
            .filter(|d| d.lumiere.is_some())
            .count()
            >= 3,
        "les trois devantures projetent leur lumière"
    );
    assert!(scene.devantures.iter().all(|d| !d.texture.is_empty()));
}

#[test]
fn la_ruelle_texturee_a_ses_limites_invisibles() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert!(scene.sol.texture.is_some(), "sol asphalté");
    assert!(
        scene.boites.iter().filter(|b| b.texture.is_some()).count() >= 9,
        "façades et trottoir texturés"
    );
    let trottoir = scene
        .boites
        .iter()
        .find(|b| !b.collision && b.texture.as_deref() == Some("textures/trottoir.png"))
        .expect("trottoir sans collider");
    assert!(trottoir.visuel && trottoir.texture.is_some());
    assert_eq!(
        scene
            .boites
            .iter()
            .filter(|b| !b.visuel && b.collision)
            .count(),
        4,
        "quatre collisions invisibles pour les matte paintings"
    );
    assert_eq!(
        scene
            .devantures
            .iter()
            .filter(|d| d.texture.starts_with("textures/ville_")
                && d.emissif
                && d.lumiere.is_none())
            .count(),
        4,
        "quatre vues peintes non éclairées sans lumière projetée"
    );
}

#[test]
fn la_sequence_du_rebelle_est_declaree() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert!(scene
        .interlocuteurs
        .iter()
        .any(|placement| placement.id == "rebelle_ruelle"));
    let rebelle = interlocuteurs_embarques();
    let definition = rebelle
        .definition("rebelle_ruelle")
        .expect("rebelle présent");
    assert_eq!(
        definition.etapes.len(),
        2,
        "deux étapes après le dialogue initial"
    );
    assert!(
        !definition.etapes[0].capture,
        "la première étape ne capture pas"
    );
    assert!(
        definition.etapes[1].capture,
        "la dernière étape capture le joueur"
    );
    assert!(
        definition.etapes.iter().all(|e| !e.repliques.is_empty()),
        "chaque étape a ses répliques"
    );
    assert_eq!(
        definition.etapes[0].trace_requise.as_deref(),
        Some("trace_rebelle_1")
    );
    assert_eq!(
        definition.etapes[1].trace_requise.as_deref(),
        Some("trace_rebelle_2")
    );
    assert!(definition
        .etapes
        .iter()
        .all(|etape| !etape.repliques_trace_requise.is_empty()));
}

#[test]
fn la_quete_et_son_indicateur_sont_declares() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    let pnj = scene
        .interlocuteurs
        .iter()
        .find(|placement| placement.id == "pnj_ruelle")
        .expect("PNJ présent");
    let definitions = interlocuteurs_embarques();
    let definition_pnj = definitions
        .definition("pnj_ruelle")
        .expect("définition PNJ");
    assert_eq!(definition_pnj.quetes, ["poursuite_rebelle"]);
    let indicateurs = scene
        .indicateurs_quete
        .as_ref()
        .expect("indicateurs de quête");
    assert!(
        indicateurs.fleche_objet.decalage.y < indicateurs.fleche.decalage.y,
        "les objets au sol doivent avoir des flèches plus basses"
    );
    let indicateur = pnj.indicateur_quete.as_ref().expect("indicateur PNJ");
    assert!(indicateur.taille > 0.0);
    assert!(indicateur.decalage.y > 1.2);

    let rebelle = definitions
        .definition("rebelle_ruelle")
        .expect("rebelle présent");
    assert_eq!(rebelle.requiert_quete.as_deref(), Some("poursuite_rebelle"));
    assert_eq!(rebelle.repliques_verrouillees, ["Parle d'abord au PNJ."]);
}

#[test]
fn les_definitions_de_quete_sont_dans_le_ron_dedie() {
    let quetes = QuetesDonnees::embarquees().expect("RON des quêtes");
    assert_eq!(quetes.quetes.len(), 2);
    let assistant = quetes
        .quetes
        .iter()
        .find(|quete| quete.id == "assistant_autonome")
        .expect("quête de l'assistant");
    assert_eq!(assistant.objets_requis(), Some(10));
    assert_eq!(assistant.nom, "Assistant autonome");
    assert_eq!(
        assistant.recompense.expect("récompense prairie").quantite,
        100
    );
    assert_eq!(
        assistant.type_quete,
        TypeQuete::Collecte { objets_requis: 10 }
    );
    assert_eq!(assistant.repliques_offre.len(), 3);
    let pursuit = quetes
        .quetes
        .iter()
        .find(|quete| quete.id == "poursuite_rebelle")
        .expect("quête de poursuite");
    assert!(!pursuit.repliques_offre.is_empty());
    assert_eq!(pursuit.nom, "Poursuite du rebelle");
    assert_eq!(
        pursuit.recompense.expect("récompense cyberpunk").quantite,
        100
    );
}

#[test]
fn la_prairie_est_enrichie_et_bornee() {
    let scene = analyser_scene(SceneDonnees::prairie_embarquee()).expect("prairie");
    assert!(scene.ambiance.jour, "la prairie est en pleine journée");
    assert!(scene.sol.texture.is_none(), "prairie sans texture");
    assert!(scene.sol.couleur[1] > scene.sol.couleur[0], "sol vert");
    assert!(
        scene
            .pelouses
            .iter()
            .all(|pelouse| pelouse.couleur != scene.sol.couleur),
        "aucune pelouse ne doit reprendre la couleur exacte du sol"
    );
    assert!(scene.pelouses.len() >= 3, "plusieurs zones de pelouse");
    assert!(
        scene
            .pelouses
            .iter()
            .all(|pelouse| pelouse.nombre_touffes >= 12),
        "chaque zone est densément peuplée"
    );
    assert!(
        scene
            .pelouses
            .iter()
            .all(|pelouse| pelouse.rayon_deformation > 0.0),
        "chaque zone peut se déformer"
    );
    assert!(scene.vent.vitesse > 0.0, "vent animé");
    assert!(scene.vent.amplitude > 0.0, "vent visible");
    assert!(scene.modeles.is_empty(), "aucun modèle décoratif");
    assert_eq!(
        scene.interlocuteurs.len(),
        1,
        "le PNJ de la prairie est présent"
    );
    let pnj = &scene.interlocuteurs[0];
    assert_eq!(pnj.id, "pnj_prairie");
    let interlocuteurs = interlocuteurs_embarques();
    let definition_pnj = interlocuteurs
        .definition("pnj_prairie")
        .expect("définition du PNJ de prairie");
    assert_eq!(definition_pnj.quetes, ["assistant_autonome"]);
    let definitions = QuetesDonnees::embarquees().expect("RON des quêtes");
    let quete = definitions
        .quetes
        .iter()
        .find(|quete| quete.id == "assistant_autonome")
        .expect("définition de la quête de l'assistant");
    assert_eq!(quete.objets_requis(), Some(10));
    assert_eq!(quete.repliques_offre.len(), 3);
    assert_eq!(scene.objets_quete.len(), 10, "dix composants à ramasser");
    assert!(
        scene
            .objets_quete
            .iter()
            .all(|objet| objet.quete == "assistant_autonome"),
        "tous les objets appartiennent à la même quête"
    );
    assert!(scene.devantures.is_empty(), "aucune devanture");
    assert!(
        scene.boites.iter().all(|b| !b.visuel),
        "seules les limites sont des boîtes invisibles"
    );
    assert_eq!(
        scene
            .boites
            .iter()
            .filter(|b| !b.visuel && b.collision)
            .count(),
        4,
        "quatre collisions invisibles aux bords"
    );
}

#[test]
fn la_ruelle_varie_ses_textures_et_ses_modeles() {
    let scene = analyser_scene(SceneDonnees::embarquee()).expect("scène cyberpunk");
    for texture in [
        "textures/facade_a.png",
        "textures/facade_b.png",
        "textures/facade_c.png",
        "textures/facade_d.png",
    ] {
        assert!(
            scene
                .boites
                .iter()
                .any(|b| b.texture.as_deref() == Some(texture)),
            "texture de façade absente: {texture}"
        );
    }
    assert!(
        !scene.modeles.iter().any(|m| m.chemin == "cube_test.gltf"),
        "le cube bleu ne doit plus être dans la scène"
    );
    let cables = scene
        .modeles
        .iter()
        .find(|m| m.chemin == "modeles/cables.glb")
        .expect("câbles placés");
    assert!(cables.demi_dimensions_collision.is_none());
}

#[test]
fn les_couleurs_inline_restent_acceptes() {
    let texte = SceneDonnees::embarquee().replace(
        "couleur: \"sol_asphalte_grise\"",
        "couleur: (0.42, 0.45, 0.52, 1.0)",
    );
    let scene = analyser_scene(&texte).expect("couleur inline dans la scène");
    assert_eq!(scene.sol.couleur, [0.42, 0.45, 0.52, 1.0]);
}

#[test]
fn les_anciens_noms_d_astre_sont_acceptes() {
    let texte = SceneDonnees::embarquee()
        .replace("astre_direction", "lune_direction")
        .replace("astre_couleur", "lune_couleur");
    let scene = analyser_scene(&texte).expect("anciens noms RON");
    assert_eq!(scene.ambiance.astre_direction, Vec3::new(0.5, 1.0, 0.3));
    assert_eq!(scene.ambiance.astre_couleur, Vec3::new(0.35, 0.4, 0.6));
}

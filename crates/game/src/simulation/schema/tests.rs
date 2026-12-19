//! Tests du schéma de scène embarquée.

use super::*;

#[test]
fn la_scene_embarquee_est_valide() {
    let scene = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène cyberpunk");
    assert!(scene.boites.len() >= 8, "ruelle peuplée");
    assert!(!scene.modeles.is_empty(), "au moins un modèle glTF placé");
    assert!(
        scene.interlocuteurs.iter().any(|i| i.nom == "Rebelle"),
        "le rebelle du scénario est placé"
    );
}

#[test]
fn le_mur_de_reference_bloque_le_nord() {
    let scene = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène cyberpunk");
    let mur = &scene.mur_reference;
    assert!(mur.centre.z < 0.0, "mur au nord du départ");
    assert!(mur.demi_dimensions.x >= 3.0, "mur plus large que la ruelle");
}

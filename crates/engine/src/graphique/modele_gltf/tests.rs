//! Tests du module `modele_gltf` (déclaré depuis `../modele_gltf.rs`).

use super::*;
use std::path::PathBuf;

fn chemin_cube_test() -> PathBuf {
    chemin_asset("cube_test.gltf")
}

#[test]
fn le_cube_test_est_analyse() {
    let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
    assert_eq!(donnees.len(), 1, "un seul sous-maillage attendu");
    assert_eq!(
        donnees[0].sommets.len(),
        24,
        "24 sommets (normales par face)"
    );
    assert_eq!(
        donnees[0].indices.len(),
        36,
        "36 indices (6 faces triangulées)"
    );
    assert_eq!(
        donnees[0].locale,
        Mat4::IDENTITY,
        "nœud racine sans transform"
    );
    assert_eq!(donnees[0].sommets[0].position, [-0.5, -0.5, 0.5]);
    assert_eq!(donnees[0].sommets[0].normale, [0.0, 0.0, 1.0]);
    let indices_attendus: Vec<u32> = (0..6)
        .flat_map(|face| {
            let base = face * 4;
            [base, base + 1, base + 2, base, base + 2, base + 3]
        })
        .collect();
    assert_eq!(donnees[0].indices, indices_attendus, "indices par face");
}

#[test]
fn la_couleur_de_base_est_cuite_dans_les_sommets() {
    let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
    let attendue = [0.2, 0.5, 0.9, 1.0];
    for sommet in &donnees[0].sommets {
        for (canal, valeur) in sommet.couleur.iter().zip(attendue) {
            assert!(
                (canal - valeur).abs() < 1e-6,
                "couleur du sommet {canal} != {valeur}"
            );
        }
    }
}

#[test]
fn les_normales_sont_unitaires() {
    let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
    for sommet in &donnees[0].sommets {
        let normale = glam::Vec3::from(sommet.normale);
        let longueur = normale.length();
        assert!(
            (longueur - 1.0).abs() < 1e-4,
            "normale non unitaire: {normale}"
        );
    }
}

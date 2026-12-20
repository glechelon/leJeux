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

#[test]
fn la_mire_texture_est_analysee_avec_ses_uv_et_son_image() {
    let donnees = analyser(&chemin_asset("mire_texture.gltf")).expect("analyse de la mire");
    assert_eq!(donnees.len(), 1, "un seul sous-maillage attendu");
    let image = donnees[0].image.as_ref().expect("image décodée");
    assert_eq!((image.largeur, image.hauteur), (8, 8));
    assert_eq!(image.pixels.len(), 8 * 8 * 4, "pixels RGBA8");
    assert_eq!(
        &image.pixels[0..4],
        &[255, 0, 0, 255],
        "premier pixel = quadrant rouge"
    );
    let uvs: Vec<[f32; 2]> = donnees[0].sommets.iter().map(|s| s.uv).collect();
    assert_eq!(
        uvs,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        "UV lus dans l'ordre des sommets"
    );
}

#[test]
fn la_voiture_carbone_et_ses_neons_sont_analyses() {
    let donnees = analyser(&chemin_asset("modeles/voiture_futuriste.glb"))
        .expect("analyse de la voiture futuriste");
    assert!(
        donnees.iter().any(|d| d.emission),
        "au moins un néon émissif"
    );
    let image = donnees
        .iter()
        .find_map(|d| d.image.as_ref())
        .expect("texture carbone décodée");
    assert_eq!((image.largeur, image.hauteur), (512, 512));
}

#[test]
fn les_personnages_chibi_sont_rigides_et_poses_au_sol() {
    for nom in ["punk.glb", "pnj_cyberpunk.glb", "rebelle.glb"] {
        let chemin = chemin_asset(&format!("modeles/{nom}"));
        let (document, _, _) = gltf::import(&chemin).expect("lecture des nœuds du personnage");
        let noms_noeuds = document
            .nodes()
            .map(|noeud| noeud.name().unwrap_or("").to_owned())
            .collect::<Vec<_>>();
        for piece in [
            "personnage",
            "torse",
            "tete",
            "bras_gauche",
            "bras_droit",
            "jambe_gauche",
            "jambe_droit",
        ] {
            assert!(
                noms_noeuds.iter().any(|nom_noeud| nom_noeud == piece),
                "{nom}: nœud {piece} manquant"
            );
        }

        let donnees = analyser(&chemin).expect("analyse du personnage chibi");
        let mut minimum_y = f32::INFINITY;
        let mut maximum_y = f32::NEG_INFINITY;
        let mut triangles = 0;
        for sous_maillage in &donnees {
            triangles += sous_maillage.indices.len() / 3;
            for sommet in &sous_maillage.sommets {
                let point = sous_maillage
                    .locale
                    .transform_point3(glam::Vec3::from(sommet.position));
                minimum_y = minimum_y.min(point.y);
                maximum_y = maximum_y.max(point.y);
            }
        }
        assert!(minimum_y.abs() < 0.0001, "{nom}: pieds sous le sol");
        assert!(
            (maximum_y - 1.2).abs() < 0.0001,
            "{nom}: hauteur incorrecte: {maximum_y}"
        );
        assert!(triangles < 500, "{nom}: modèle encore trop dense");
    }
}

#[test]
fn les_rotations_locales_suivent_la_hierarchie() {
    let donnees = analyser_modele(&chemin_asset("modeles/punk.glb"))
        .expect("analyse de l'arborescence du personnage");
    let indice = |nom| {
        donnees
            .noeuds
            .iter()
            .position(|noeud| noeud.nom == nom)
            .expect("nœud du personnage")
    };
    let torse = indice("torse");
    let tete = indice("tete");
    let jambe = indice("jambe_gauche");
    assert_eq!(donnees.noeuds[torse].parent, Some(0));
    assert_eq!(donnees.noeuds[tete].parent, Some(torse));
    assert_eq!(donnees.noeuds[jambe].parent, Some(0));

    let statiques = transformations_mondiales(&donnees.noeuds, &RotationsLocales::default());
    let rotation = Mat4::from_rotation_z(0.2);
    let mut rotations = RotationsLocales::default();
    rotations.insert("torse".to_owned(), rotation);
    let animees = transformations_mondiales(&donnees.noeuds, &rotations);
    assert_eq!(animees[torse], statiques[torse] * rotation);
    assert_ne!(animees[tete], statiques[tete]);
    assert_eq!(animees[jambe], statiques[jambe]);
}

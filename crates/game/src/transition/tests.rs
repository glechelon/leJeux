use super::*;

#[test]
fn le_fondu_passe_par_le_noir_puis_revient() {
    let mut transition = Transition::nouvelle();
    assert!(!transition.active());
    assert_eq!(transition.opacite(), 0.0);

    transition.demarrer();
    assert!(!transition.mettre_a_jour(DUREE_FONDU / 2.0));
    assert!((transition.opacite() - 0.5).abs() < 1e-6);

    assert!(transition.mettre_a_jour(DUREE_FONDU / 2.0));
    assert_eq!(transition.opacite(), 1.0);
    assert!(!transition.mettre_a_jour(0.0));

    transition.mettre_a_jour(DUREE_NOIR);
    assert!((transition.opacite() - 1.0).abs() < 1e-6);
    transition.mettre_a_jour(DUREE_FONDU / 2.0);
    assert!((transition.opacite() - 0.5).abs() < 1e-6);
    transition.mettre_a_jour(DUREE_FONDU / 2.0);
    assert!(!transition.active());
    assert_eq!(transition.opacite(), 0.0);
}

#[test]
fn le_declenchement_ne_redemarre_pas_un_fondu_en_cours() {
    let mut transition = Transition::nouvelle();
    transition.demarrer();
    transition.mettre_a_jour(DUREE_FONDU / 2.0);
    transition.demarrer();
    assert!((transition.opacite() - 0.5).abs() < 1e-6);
}

use super::PasFixe;

#[test]
fn duree_nulle_ou_negative_ne_fait_aucun_pas() {
    let mut pas_fixe = PasFixe::nouveau(0.25);
    assert_eq!(pas_fixe.avancer(0.0), 0);
    assert_eq!(pas_fixe.avancer(-1.0), 0);
}

#[test]
fn une_duree_egale_au_pas_fait_un_pas() {
    let mut pas_fixe = PasFixe::nouveau(0.25);
    assert_eq!(pas_fixe.avancer(0.25), 1);
    assert_eq!(pas_fixe.avancer(0.25), 1);
}

#[test]
fn les_durees_s_accumulent_entre_les_images() {
    let mut pas_fixe = PasFixe::nouveau(0.25);
    assert_eq!(pas_fixe.avancer(0.125), 0);
    assert_eq!(pas_fixe.avancer(0.125), 1);
}

#[test]
fn un_rattrapage_fait_plusieurs_pas_d_un_coup_sans_derive() {
    let mut pas_fixe = PasFixe::nouveau(0.25);
    assert_eq!(pas_fixe.avancer(0.5), 2);
    assert_eq!(pas_fixe.avancer(0.5), 2);
}

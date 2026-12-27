use glam::Vec3;

use super::*;

#[test]
fn le_zoom_se_borne_aux_limites() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    camera.zoomer(-100.0);
    camera.zoomer(500.0);
    assert!(camera.position().distance(Vec3::ZERO) <= 25.0 + 1e-4);
}

#[test]
fn l_elevation_se_borne_aux_limites() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    camera.orbiter(0.0, 10.0);
    camera.orbiter(0.0, -20.0);
    assert!(camera.position().y >= 0.0);
}

#[test]
fn la_vue_place_la_cible_devant_l_oeil() {
    let cible = Vec3::new(1.0, 0.5, -2.0);
    let camera = CameraOrbitale::nouvelle(cible, 4.0);
    let point_vue = camera.matrice_vue() * cible.extend(1.0);
    assert!((point_vue.x).abs() < 1e-4);
    assert!((point_vue.y).abs() < 1e-4);
    assert!((point_vue.z + 4.0).abs() < 1e-4);
}

#[test]
fn l_azimut_fait_tourner_la_position_autour_de_la_cible() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    let position_initiale = camera.position();
    camera.orbiter(std::f32::consts::PI, 0.0);
    let distance_initiale = position_initiale.distance(Vec3::ZERO);
    let distance_finale = camera.position().distance(Vec3::ZERO);
    assert!((distance_initiale - distance_finale).abs() < 1e-4);
    assert!(position_initiale.distance(camera.position()) > distance_initiale);
}

#[test]
fn la_souris_est_prioritaire_pendant_le_delai_manuel() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    camera.orbiter(0.5, 0.0);
    let azimut_manuel = camera.azimut();

    camera.suivre_azimut(0.0, 0.1);

    assert_eq!(camera.azimut(), azimut_manuel);
}

#[test]
fn le_suivi_automatique_recentre_l_azimut() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    camera.orbiter(1.0, 0.0);

    for _ in 0..180 {
        camera.suivre_azimut(0.0, 1.0 / 60.0);
    }

    let ecart = camera.azimut();
    assert!(ecart.abs() < 0.05 || (ecart - std::f32::consts::TAU).abs() < 0.05);
}

#[test]
fn la_position_de_la_camera_est_bornee() {
    let mut camera = CameraOrbitale::nouvelle(Vec3::new(1.8, 1.0, 1.8), 5.0);
    camera.definir_bornes(Vec3::new(-2.0, 0.5, -2.0), Vec3::new(2.0, 10.0, 2.0));

    let position = camera.position();
    assert!(position.x <= 2.0 && position.x >= -2.0);
    assert!(position.y >= 0.5 && position.y <= 10.0);
    assert!(position.z <= 2.0 && position.z >= -2.0);
}

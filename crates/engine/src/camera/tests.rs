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

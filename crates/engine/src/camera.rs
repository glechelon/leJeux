use glam::{Mat4, Vec3};

pub struct CameraOrbitale {
    cible: Vec3,
    azimut: f32,
    elevation: f32,
    distance: f32,
    elevation_min: f32,
    elevation_max: f32,
    distance_min: f32,
    distance_max: f32,
}

impl CameraOrbitale {
    pub fn nouvelle(cible: Vec3, distance: f32) -> Self {
        Self {
            cible,
            azimut: 0.8,
            elevation: 0.6,
            distance,
            elevation_min: 0.08,
            elevation_max: 1.52,
            distance_min: 1.0,
            distance_max: 25.0,
        }
    }

    pub fn orbiter(&mut self, delta_azimut: f32, delta_elevation: f32) {
        self.azimut += delta_azimut;
        self.elevation = (self.elevation + delta_elevation)
            .clamp(self.elevation_min, self.elevation_max);
    }

    pub fn zoomer(&mut self, delta: f32) {
        self.distance =
            (self.distance + delta).clamp(self.distance_min, self.distance_max);
    }

    pub fn position(&self) -> Vec3 {
        let (sin_azimut, cos_azimut) = self.azimut.sin_cos();
        let (sin_elevation, cos_elevation) = self.elevation.sin_cos();
        self.cible
            + self.distance
                * Vec3::new(
                    cos_elevation * sin_azimut,
                    sin_elevation,
                    cos_elevation * cos_azimut,
                )
    }

    pub fn matrice_vue(&self) -> Mat4 {
        Mat4::look_at_rh(self.position(), self.cible, Vec3::Y)
    }

    pub fn matrice_projection(&self, ratio: f32) -> Mat4 {
        Mat4::perspective_rh(60.0_f32.to_radians(), ratio, 0.1, 100.0)
    }
}

#[cfg(test)]
mod tests {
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
}

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

const DELAI_ORBITE_MANUELLE: f32 = 1.0;
const VITESSE_RECENTRAGE: f32 = 4.0;

pub struct CameraOrbitale {
    cible: Vec3,
    azimut: f32,
    elevation: f32,
    distance: f32,
    elevation_min: f32,
    elevation_max: f32,
    distance_min: f32,
    distance_max: f32,
    delai_orbite_manuelle: f32,
    bornes: Option<(Vec3, Vec3)>,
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
            delai_orbite_manuelle: 0.0,
            bornes: None,
        }
    }

    pub fn definir_cible(&mut self, cible: Vec3) {
        self.cible = cible;
    }

    pub fn definir_bornes(&mut self, minimum: Vec3, maximum: Vec3) {
        self.bornes = Some((minimum, maximum));
    }

    pub fn azimut(&self) -> f32 {
        self.azimut
    }

    pub fn orbiter(&mut self, delta_azimut: f32, delta_elevation: f32) {
        self.azimut = (self.azimut + delta_azimut).rem_euclid(TAU);
        self.elevation =
            (self.elevation + delta_elevation).clamp(self.elevation_min, self.elevation_max);
        self.delai_orbite_manuelle = DELAI_ORBITE_MANUELLE;
    }

    pub fn suivre_azimut(&mut self, azimut_cible: f32, dt: f32) {
        let dt = dt.max(0.0);
        self.delai_orbite_manuelle = (self.delai_orbite_manuelle - dt).max(0.0);
        if self.delai_orbite_manuelle > 0.0 {
            return;
        }

        let difference = (azimut_cible - self.azimut + PI).rem_euclid(TAU) - PI;
        let facteur = 1.0 - (-VITESSE_RECENTRAGE * dt).exp();
        self.azimut = (self.azimut + difference * facteur).rem_euclid(TAU);
    }

    pub fn zoomer(&mut self, delta: f32) {
        self.distance = (self.distance + delta).clamp(self.distance_min, self.distance_max);
    }

    pub fn position(&self) -> Vec3 {
        let (sin_azimut, cos_azimut) = self.azimut.sin_cos();
        let (sin_elevation, cos_elevation) = self.elevation.sin_cos();
        let position = self.cible
            + self.distance
                * Vec3::new(
                    cos_elevation * sin_azimut,
                    sin_elevation,
                    cos_elevation * cos_azimut,
                );
        if let Some((minimum, maximum)) = self.bornes {
            Vec3::new(
                position.x.clamp(minimum.x, maximum.x),
                position.y.clamp(minimum.y, maximum.y),
                position.z.clamp(minimum.z, maximum.z),
            )
        } else {
            position
        }
    }

    pub fn matrice_vue(&self) -> Mat4 {
        glam::camera::rh::view::look_at_mat4(self.position(), self.cible, Vec3::Y)
    }

    pub fn matrice_projection(&self, ratio: f32) -> Mat4 {
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), ratio, 0.1, 100.0)
    }
}

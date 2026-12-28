//! Calcul pur du vent visuel, indépendant de la simulation.

use crate::simulation::schema::VentScene;

pub(crate) fn angle(temps: f32, phase: f32, vent: VentScene) -> f32 {
    (temps * vent.vitesse + phase).sin() * vent.amplitude
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn le_vent_oscille_avec_le_temps_et_la_phase() {
        let vent = VentScene {
            vitesse: 1.0,
            amplitude: 0.1,
        };
        assert!((angle(FRAC_PI_2, 0.0, vent) - 0.1).abs() < 1e-6);
        assert!((angle(0.0, FRAC_PI_2, vent) - 0.1).abs() < 1e-6);
        assert!(angle(FRAC_PI_2, FRAC_PI_2, vent).abs() < 1e-6);
    }
}

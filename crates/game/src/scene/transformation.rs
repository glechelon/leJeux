use glam::Vec3;

use crate::simulation::ScanPoursuite;

const DEBUT_TRAJET_SCAN: f32 = 0.15;
const PASSAGES_SCAN: f32 = 3.0;
const HAUTEUR_SCAN_JOUEUR: f32 = 0.4;
const HAUTEUR_SCAN_MAX: f32 = 1.8;
const HAUTEUR_SCAN_MIN: f32 = 0.05;
const REBOND_INDICATEUR: f32 = 0.12;
pub(crate) const PERIODE_REBOND_INDICATEUR: f32 = std::f32::consts::TAU / 4.0;

pub(crate) fn transformation_indicateur(temps: f32) -> Vec3 {
    Vec3::Y * (REBOND_INDICATEUR * (temps * 4.0).sin().abs())
}

pub(crate) fn transformation_scan(scan: &ScanPoursuite, position_trace: Vec3) -> (Vec3, f32) {
    let progression = scan.progression();
    if progression < DEBUT_TRAJET_SCAN {
        let fraction = progression / DEBUT_TRAJET_SCAN;
        let depart = Vec3::new(scan.position_depart.x, 0.0, scan.position_depart.z);
        let arrivee = Vec3::new(position_trace.x, 0.0, position_trace.z);
        return (
            depart.lerp(arrivee, fraction),
            scan.position_depart.y + HAUTEUR_SCAN_JOUEUR,
        );
    }
    let balayage = (progression - DEBUT_TRAJET_SCAN) / (1.0 - DEBUT_TRAJET_SCAN);
    let passage = (balayage * PASSAGES_SCAN).fract();
    let hauteur = HAUTEUR_SCAN_MAX + (HAUTEUR_SCAN_MIN - HAUTEUR_SCAN_MAX) * passage;
    (
        Vec3::new(position_trace.x, 0.0, position_trace.z),
        position_trace.y + hauteur,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(temps: f32) -> ScanPoursuite {
        ScanPoursuite {
            quete: "poursuite_rebelle".to_owned(),
            trace: "trace_rebelle_1".to_owned(),
            position_depart: Vec3::new(0.0, 0.6, 0.0),
            temps,
            source: crate::simulation::SourceScan::ToucheE,
        }
    }

    #[test]
    fn le_rebond_de_l_indicateur_oscille_au_dessus_de_sa_base() {
        assert_eq!(transformation_indicateur(0.0), Vec3::ZERO);
        assert!(
            (transformation_indicateur(std::f32::consts::FRAC_PI_8) - Vec3::Y * REBOND_INDICATEUR)
                .length()
                < 1e-6
        );
        assert!(transformation_indicateur(std::f32::consts::FRAC_PI_4).length() < 1e-6);
    }

    #[test]
    fn le_scan_commence_au_joueur_puis_se_centre_sur_la_trace() {
        let position_trace = Vec3::new(2.0, 0.0, -3.0);
        let (centre_initial, hauteur_initiale) = transformation_scan(&scan(0.0), position_trace);
        assert_eq!(centre_initial, Vec3::ZERO);
        assert!((hauteur_initiale - 1.0).abs() < 0.0001);

        let (centre_balayage, _) = transformation_scan(&scan(0.9), position_trace);
        assert_eq!(centre_balayage, position_trace);
    }

    #[test]
    fn le_scan_reste_dans_les_hauteurs_du_balayage() {
        let position_trace = Vec3::new(2.0, 0.0, -3.0);
        for temps in [0.3, 0.6, 0.9, 1.2, 1.5] {
            let (_, hauteur) = transformation_scan(&scan(temps), position_trace);
            assert!((0.05..=1.8).contains(&hauteur));
        }
    }
}

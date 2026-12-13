use glam::Vec3;

use engine::graphique::{Maillage, Sommet};

pub struct Scene {
    pub cube: Maillage,
    pub sol: Maillage,
}

pub fn construire(device: &wgpu::Device) -> Scene {
    let (sommets_cube, indices_cube) = geometrie_cube(1.0, [0.92, 0.45, 0.20, 1.0]);
    let sommets_cube = deplacer(sommets_cube, Vec3::new(0.0, 0.5, 0.0));
    let cube = Maillage::nouveau(device, &sommets_cube, &indices_cube);

    let (sommets_sol, indices_sol) = geometrie_plan(16.0, 16.0, [0.55, 0.58, 0.50, 1.0]);
    let sol = Maillage::nouveau(device, &sommets_sol, &indices_sol);

    Scene { cube, sol }
}

fn deplacer(sommets: Vec<Sommet>, decalage: Vec3) -> Vec<Sommet> {
    sommets
        .into_iter()
        .map(|mut sommet| {
            let position = Vec3::from_array(sommet.position) + decalage;
            sommet.position = position.to_array();
            sommet
        })
        .collect()
}

fn geometrie_cube(cote: f32, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let h = cote / 2.0;
    let faces = [
        (Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
    ];

    let mut sommets = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (normale, tangente_u, tangente_v) in faces {
        let centre = normale * h;
        for (du, dv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let position = centre + tangente_u * (du * h) + tangente_v * (dv * h);
            sommets.push(Sommet::nouveau(position, normale, couleur));
        }
        let base = (sommets.len() - 4) as u16;
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (sommets, indices)
}

fn geometrie_plan(largeur: f32, profondeur: f32, couleur: [f32; 4]) -> (Vec<Sommet>, Vec<u16>) {
    let demi_largeur = largeur / 2.0;
    let demi_profondeur = profondeur / 2.0;
    let sommets = vec![
        Sommet::nouveau(
            Vec3::new(-demi_largeur, 0.0, -demi_profondeur),
            Vec3::Y,
            couleur,
        ),
        Sommet::nouveau(
            Vec3::new(demi_largeur, 0.0, -demi_profondeur),
            Vec3::Y,
            couleur,
        ),
        Sommet::nouveau(
            Vec3::new(demi_largeur, 0.0, demi_profondeur),
            Vec3::Y,
            couleur,
        ),
        Sommet::nouveau(
            Vec3::new(-demi_largeur, 0.0, demi_profondeur),
            Vec3::Y,
            couleur,
        ),
    ];
    let indices = vec![0, 1, 2, 0, 2, 3];
    (sommets, indices)
}

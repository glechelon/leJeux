mod geometrie;

use glam::Vec3;

use engine::graphique::Maillage;

pub struct Scene {
    pub cube: Maillage,
    pub sol: Maillage,
}

pub fn construire(device: &wgpu::Device) -> Scene {
    let (sommets_cube, indices_cube) = geometrie::geometrie_cube(1.0, [0.92, 0.45, 0.20, 1.0]);
    let sommets_cube = geometrie::deplacer(sommets_cube, Vec3::new(0.0, 0.5, 0.0));
    let cube = Maillage::nouveau(device, &sommets_cube, &indices_cube);

    let (sommets_sol, indices_sol) = geometrie::geometrie_plan(16.0, 16.0, [0.55, 0.58, 0.50, 1.0]);
    let sol = Maillage::nouveau(device, &sommets_sol, &indices_sol);

    Scene { cube, sol }
}

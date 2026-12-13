use engine::camera::CameraOrbitale;
use engine::graphique::HarnaisOffscreen;
use game::scene::Scene;
use game::simulation::Monde;
use glam::Vec3;

async fn creer_device() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let adaptateur = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .expect("adaptateur Vulkan pour test offscreen");
    adaptateur
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("device test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        })
        .await
        .expect("device test")
}

fn est_orange(p: [u8; 4]) -> bool {
    p[0] > 200 && (140..210).contains(&p[1]) && (80..160).contains(&p[2]) && p[3] == 255
}

fn est_bleu_glt(p: [u8; 4]) -> bool {
    p[3] == 255 && p[2] > 100 && p[2] > p[1] && p[1] > p[0]
}

#[test]
fn le_personnage_est_rendu_au_centre_de_l_ecran() {
    let (device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene =
        Scene::construire(&device, harnais.disposition_modele()).expect("construction de la scène");

    let mut monde = Monde::nouveau();
    let entrees = game::simulation::Entrees::default();
    monde.mettre_a_jour(1.0 / 60.0, &entrees);
    let position = monde.position_personnage();

    let mut camera = CameraOrbitale::nouvelle(position, 5.0);
    camera.definir_cible(position + Vec3::Y * 0.8);

    let image = harnais.rendre(&device, &queue, &camera, &scene.maillages(position));

    let oranges = image
        .chunks_exact(4)
        .filter(|p| est_orange([p[0], p[1], p[2], p[3]]))
        .count();

    assert!(
        oranges > 500,
        "le personnage orange devrait être visible: \
         {oranges} pixels orange trouvés"
    );
}

#[test]
fn le_cube_gltf_est_rendu_avec_sa_couleur_de_base() {
    let (device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene =
        Scene::construire(&device, harnais.disposition_modele()).expect("construction de la scène");

    let position_cube = Vec3::new(2.5, 0.5, -3.0);
    let mut camera = CameraOrbitale::nouvelle(position_cube, 4.0);
    camera.definir_cible(position_cube);

    let image = harnais.rendre(&device, &queue, &camera, &scene.maillages(position_cube));

    let bleus = image
        .chunks_exact(4)
        .filter(|p| est_bleu_glt([p[0], p[1], p[2], p[3]]))
        .count();

    assert!(
        bleus > 300,
        "le cube glTF bleu devrait être visible: \
         {bleus} pixels bleus trouvés"
    );
}

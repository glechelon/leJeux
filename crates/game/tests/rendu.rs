use engine::camera::CameraOrbitale;
use engine::graphique::HarnaisOffscreen;
use game::scene::Scene;
use glam::Vec3;

// L'instance est rendue par la valeur de retour : si elle est droppée
// pendant que le device vit, le loader Vulkan décharge les pilotes. Le
// backend est restreint à Vulkan et le flag expose dzn (non conforme) —
// sinon l'adaptateur GL/EGL de WSLg est choisi et le device meurt.
async fn creer_device() -> (wgpu::Instance, wgpu::Device, wgpu::Queue) {
    let description = wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        flags: wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER,
        ..Default::default()
    };
    let instance = wgpu::Instance::new(&description);
    let adaptateur = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .expect("adaptateur Vulkan pour test offscreen");
    let (device, queue) = adaptateur
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("device test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        })
        .await
        .expect("device test");
    (instance, device, queue)
}

fn monde_de_test() -> game::simulation::Monde {
    use game::simulation::schema::SceneDonnees;
    let donnees = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    game::simulation::Monde::nouveau(&donnees)
}

fn scene_de_test(device: &wgpu::Device, disposition: &wgpu::BindGroupLayout) -> Scene {
    use game::simulation::schema::SceneDonnees;
    let donnees = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    Scene::construire(&donnees, device, disposition).expect("construction de la scène")
}

fn est_orange(p: [u8; 4]) -> bool {
    p[0] > 200 && (140..210).contains(&p[1]) && (80..160).contains(&p[2]) && p[3] == 255
}

fn est_bleu_glt(p: [u8; 4]) -> bool {
    p[3] == 255 && p[2] > 100 && p[2] > p[1] && p[1] > p[0]
}

fn le_personnage_est_rendu_au_centre_de_l_ecran() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, harnais.disposition_modele());

    let mut monde = monde_de_test();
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

fn le_cube_gltf_est_rendu_avec_sa_couleur_de_base() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, harnais.disposition_modele());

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

fn main() {
    le_personnage_est_rendu_au_centre_de_l_ecran();
    println!("rendu: personnage au centre — ok");
    le_cube_gltf_est_rendu_avec_sa_couleur_de_base();
    println!("rendu: cube glTF — ok");
}

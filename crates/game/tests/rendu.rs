use engine::camera::CameraOrbitale;
use engine::graphique::{HarnaisOffscreen, Maillage, ModeleGltf};
use game::scene::Scene;
use glam::{Mat4, Vec3};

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

fn scene_de_test(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &engine::graphique::Dispositions,
) -> Scene {
    use game::simulation::schema::SceneDonnees;
    let donnees = SceneDonnees::analyser(SceneDonnees::embarquee()).expect("scène embarquée");
    Scene::construire(&donnees, device, queue, dispositions).expect("construction de la scène")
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
    let scene = scene_de_test(&device, &queue, harnais.dispositions());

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
    let scene = scene_de_test(&device, &queue, harnais.dispositions());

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

fn pixels_correspondants(image: &[u8], predicate: impl Fn([u8; 4]) -> bool) -> usize {
    image
        .chunks_exact(4)
        .filter(|p| predicate([p[0], p[1], p[2], p[3]]))
        .count()
}

fn le_modele_texture_affiche_ses_quatre_couleurs() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let modele = ModeleGltf::charger(
        &engine::graphique::chemin_asset("mire_texture.gltf"),
        &device,
        &queue,
        harnais.dispositions(),
    )
    .expect("chargement de la mire texture");
    let maillages: Vec<(&Maillage, Mat4)> = modele
        .sous_maillages()
        .iter()
        .map(|(maillage, locale)| (maillage, *locale))
        .collect();

    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 3.0);
    camera.definir_cible(Vec3::ZERO);
    let image = harnais.rendre(&device, &queue, &camera, &maillages);

    let rouge = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[0] > 200 && p[1] < 80 && p[2] < 80
    });
    let vert = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[1] > 200 && p[0] < 80 && p[2] < 80
    });
    let bleu = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[2] > 200 && p[0] < 80 && p[1] < 80
    });
    let blanc = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[0] > 200 && p[1] > 200 && p[2] > 200
    });
    assert!(rouge > 200, "quadrant rouge visible: {rouge} pixels");
    assert!(vert > 200, "quadrant vert visible: {vert} pixels");
    assert!(bleu > 200, "quadrant bleu visible: {bleu} pixels");
    assert!(blanc > 200, "quadrant blanc visible: {blanc} pixels");
}

fn main() {
    le_personnage_est_rendu_au_centre_de_l_ecran();
    println!("rendu: personnage au centre — ok");
    le_cube_gltf_est_rendu_avec_sa_couleur_de_base();
    println!("rendu: cube glTF — ok");
    le_modele_texture_affiche_ses_quatre_couleurs();
    println!("rendu: texture 4 couleurs — ok");
}

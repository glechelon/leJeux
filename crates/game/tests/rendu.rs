use std::collections::HashSet;

use engine::camera::CameraOrbitale;
use engine::graphique::{HarnaisOffscreen, Maillage, ModeleGltf, RotationsLocales, Sommet};
use game::menu::MenuDonnees;
use game::palette::Palette;
use game::scene::Scene;
use game::simulation::interlocuteurs::GestionnaireInterlocuteurs;
use game::simulation::quete::ObjectifQuete;
use game::simulation::schema::SceneDonnees;
use game::simulation::{ScanPoursuite, DEMI_HAUTEUR_PERSONNAGE};
use glam::{Mat4, Vec3};

fn analyser_scene(texte: &str) -> anyhow::Result<SceneDonnees> {
    let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
    SceneDonnees::analyser(texte, &palette)
}

fn analyser_menu(texte: &str) -> anyhow::Result<MenuDonnees> {
    let palette = Palette::analyser(Palette::embarquee()).expect("palette embarquée");
    MenuDonnees::analyser(texte, &palette)
}

fn interlocuteurs_embarques() -> GestionnaireInterlocuteurs {
    GestionnaireInterlocuteurs::embarquees().expect("interlocuteurs embarqués")
}

fn quete_acceptee_pour_test() -> HashSet<String> {
    HashSet::from(["poursuite_rebelle".to_owned()])
}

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

fn scene_de_test(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &engine::graphique::Dispositions,
) -> Scene {
    let donnees = analyser_scene(SceneDonnees::embarquee()).expect("scène embarquée");
    let interlocuteurs = interlocuteurs_embarques();
    Scene::construire(&donnees, &interlocuteurs, device, queue, dispositions)
        .expect("construction de la scène")
}

fn scene_prairie_de_test(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dispositions: &engine::graphique::Dispositions,
) -> Scene {
    let donnees = analyser_scene(SceneDonnees::prairie_embarquee()).expect("prairie embarquée");
    let interlocuteurs = interlocuteurs_embarques();
    Scene::construire(&donnees, &interlocuteurs, device, queue, dispositions)
        .expect("construction de la prairie")
}

fn est_bleu_glt(p: [u8; 4]) -> bool {
    p[3] == 255 && p[2] > 100 && p[2] > p[1] && p[1] > p[0]
}

fn le_personnage_est_rendu_au_centre_de_l_ecran() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, &queue, harnais.dispositions());

    // Rendu du modèle joueur seul : fond transparent, tout pixel visible
    // appartient au personnage (indépendant de sa texture).
    let position = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let monde_joueur = Mat4::from_translation(position - Vec3::Y * DEMI_HAUTEUR_PERSONNAGE);
    let maillages: Vec<(&Maillage, Mat4)> = scene
        .joueur
        .sous_maillages()
        .iter()
        .map(|(maillage, locale)| (maillage, monde_joueur * *locale))
        .collect();

    let mut camera = CameraOrbitale::nouvelle(position, 3.0);
    camera.definir_cible(position);
    let image = harnais.rendre(&device, &queue, &camera, &maillages);

    let visibles = image.chunks_exact(4).filter(|p| p[3] > 0).count();
    assert!(
        visibles > 500,
        "le personnage devrait être visible: {visibles} pixels trouvés"
    );
}

fn le_personnage_change_de_pose_avec_les_rotations() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, &queue, harnais.dispositions());
    let position = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let monde_joueur = Mat4::from_translation(position - Vec3::Y * DEMI_HAUTEUR_PERSONNAGE);
    let statiques: Vec<(&Maillage, Mat4)> = scene
        .joueur
        .sous_maillages()
        .iter()
        .map(|(maillage, locale)| (maillage, monde_joueur * *locale))
        .collect();

    let mut rotations = RotationsLocales::default();
    rotations.insert("jambe_gauche".to_owned(), Mat4::from_rotation_x(0.6));
    rotations.insert("jambe_droit".to_owned(), Mat4::from_rotation_x(-0.6));
    let animes: Vec<(&Maillage, Mat4)> = scene
        .joueur
        .maillages_avec_rotations(&rotations)
        .into_iter()
        .map(|(maillage, locale)| (maillage, monde_joueur * locale))
        .collect();

    let mut camera = CameraOrbitale::nouvelle(position, 3.0);
    camera.definir_cible(position);
    let image_statique = harnais.rendre(&device, &queue, &camera, &statiques);
    let image_animee = harnais.rendre(&device, &queue, &camera, &animes);
    let differences = compter_octets_differents(&image_statique, &image_animee);
    assert!(
        differences > 20,
        "la rotation des jambes doit modifier le rendu: {differences} octets"
    );
}

fn le_rebelle_change_de_position_visuellement() {
    use game::simulation::schema::SceneDonnees;

    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let mut scene = scene_de_test(&device, &queue, harnais.dispositions());
    let donnees = analyser_scene(SceneDonnees::embarquee()).expect("scène embarquée");
    let definitions = interlocuteurs_embarques();
    let etats_initiaux: Vec<(Vec3, f32)> = donnees
        .interlocuteurs
        .iter()
        .filter(|placement| {
            definitions
                .definition(&placement.id)
                .is_some_and(|definition| definition.modele.is_some())
        })
        .map(|placement| (placement.position, placement.rotation_y))
        .collect();
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let cible = Vec3::new(-1.2, 0.6, -3.5);
    let mut camera = CameraOrbitale::nouvelle(cible, 3.0);
    camera.definir_cible(cible);
    let image_avant = harnais.rendre(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &quete_acceptee_pour_test()),
    );

    let mut etats_deplaces = etats_initiaux;
    let rebelle = etats_deplaces
        .iter_mut()
        .find(|(position, _)| *position == Vec3::new(-1.2, 0.0, -3.5))
        .expect("rebelle visuel initial");
    rebelle.0 = Vec3::new(2.5, 0.0, -6.5);
    rebelle.1 = -45.0_f32.to_radians();
    scene.synchroniser_interlocuteurs(&etats_deplaces);
    let image_apres = harnais.rendre(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &quete_acceptee_pour_test()),
    );

    let differences = compter_octets_differents(&image_avant, &image_apres);
    assert!(
        differences > 20,
        "le déplacement du rebelle doit modifier le rendu: {differences} octets"
    );
}

fn le_cube_gltf_est_rendu_avec_sa_couleur_de_base() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let modele = ModeleGltf::charger(
        &engine::graphique::chemin_asset("cube_test.gltf"),
        &device,
        &queue,
        harnais.dispositions(),
    )
    .expect("chargement du cube de test");
    let maillages: Vec<(&Maillage, Mat4)> = modele
        .sous_maillages()
        .iter()
        .map(|(maillage, locale)| (maillage, *locale))
        .collect();

    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 4.0);
    camera.definir_cible(Vec3::ZERO);
    let image = harnais.rendre(&device, &queue, &camera, &maillages);

    let bleus = image
        .chunks_exact(4)
        .filter(|p| est_bleu_glt([p[0], p[1], p[2], p[3]]))
        .count();

    assert!(
        bleus > 300,
        "le cube glTF bleu devrait être visible: \
         {bleus} pixels bleus trouvés"
    );

    let contours = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[0] < 60 && p[1] < 60 && p[2] < 80
    });
    assert!(
        contours > 20,
        "les contours sombres devraient être visibles: {contours} pixels"
    );
    let palette = image
        .chunks_exact(4)
        .filter(|p| p[3] == 255)
        .map(|p| [p[0], p[1], p[2]])
        .collect::<std::collections::HashSet<_>>();
    assert!(
        palette.len() <= 32,
        "le cel-shading devrait limiter la palette: {} couleurs",
        palette.len()
    );
}

fn compter_octets_differents(image_a: &[u8], image_b: &[u8]) -> usize {
    image_a.iter().zip(image_b).filter(|(a, b)| a != b).count()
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

fn le_ciel_etoile_et_les_neons_sont_rendus() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, &queue, harnais.dispositions());

    // Ciel : caméra dans la ruelle, regard vers le sud ouvert pour que le
    // haut de l'écran soit ciel (les caméras orbitales peuvent sinon se
    // retrouver à l'intérieur d'un immeuble, qui recouvre alors l'écran).
    let cible = Vec3::new(0.0, 1.0, 0.0);
    let mut camera = CameraOrbitale::nouvelle(cible, 4.0);
    camera.definir_cible(cible);
    camera.orbiter(std::f32::consts::PI - 0.8, -0.5);
    let image = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(cible, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );

    // 640×4 octets par ligne, sans remplissage (2560 est multiple de 256).
    let bande_ciel = &image[..640 * 60 * 4];
    let pixels_ciel = bande_ciel
        .chunks_exact(4)
        .filter(|p| p[3] == 255 && p[2] > p[0])
        .count();
    assert!(
        pixels_ciel > 200,
        "ciel bleu nuit visible en haut : {pixels_ciel} pixels"
    );

    let etoiles = bande_ciel
        .chunks_exact(4)
        .filter(|p| p[0] > 140 && p[1] > 140 && p[2] > 140)
        .count();
    assert!(etoiles > 10, "étoiles visibles : {etoiles} pixels clairs");

    // Devantures : caméra face à la devanture magenta (orientation +X),
    // en espace libre de la ruelle.
    let neon = Vec3::new(-4.95, 1.5, -2.5);
    let mut camera_neon = CameraOrbitale::nouvelle(neon, 3.0);
    camera_neon.definir_cible(neon);
    camera_neon.orbiter(std::f32::consts::FRAC_PI_2 - 0.8, -0.5);
    let image_neon = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera_neon,
        &scene.maillages(neon, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let magenta = pixels_correspondants(&image_neon, |p| {
        p[3] == 255 && p[0] > 200 && p[2] > 150 && p[1] < 170 && p[2] > p[1] + 50
    });
    assert!(
        magenta > 100,
        "icône de devanture en pleine luminosité : {magenta} pixels"
    );
    let devanture = pixels_correspondants(&image_neon, |p| {
        p[3] == 255 && p[0] > 120 && p[0] > p[1] + 40 && p[2] > p[1] + 20
    });
    assert!(
        devanture > 500,
        "devanture magenta visible (icône, vitrine, porte) : {devanture} pixels"
    );

    // Bar : caméra face à la façade ouest, orientation +X.
    let bar = Vec3::new(-3.95, 1.5, -7.5);
    let mut camera_bar = CameraOrbitale::nouvelle(bar, 3.0);
    camera_bar.definir_cible(bar);
    camera_bar.orbiter(std::f32::consts::FRAC_PI_2 - 0.8, -0.5);
    let image_bar = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera_bar,
        &scene.maillages(bar, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let orange = pixels_correspondants(&image_bar, |p| {
        p[3] == 255 && p[0] > 200 && (100..210).contains(&p[1]) && p[2] < 150 && p[0] > p[2] + 80
    });
    assert!(orange > 100, "devanture bar visible : {orange} pixels");
}

fn la_voiture_affiche_ses_neons_emissifs() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let modele = ModeleGltf::charger(
        &engine::graphique::chemin_asset("modeles/voiture_futuriste.glb"),
        &device,
        &queue,
        harnais.dispositions(),
    )
    .expect("chargement de la voiture");
    let monde = Mat4::from_translation(Vec3::new(0.0, 0.8, 0.0));
    let maillages: Vec<(&Maillage, Mat4)> = modele
        .sous_maillages()
        .iter()
        .map(|(maillage, locale)| (maillage, monde * *locale))
        .collect();
    let cible = Vec3::new(0.0, 0.8, 0.0);
    let mut camera = CameraOrbitale::nouvelle(cible, 4.0);
    camera.definir_cible(cible);
    let image = harnais.rendre(&device, &queue, &camera, &maillages);
    let neons = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[0] < 120 && p[1] > 180 && p[2] > 180
    });
    assert!(neons > 20, "néons cyan de voiture visibles: {neons} pixels");
}

fn la_prairie_est_rendue() {
    use game::simulation::schema::SceneDonnees;

    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let donnees = analyser_scene(SceneDonnees::prairie_embarquee()).expect("prairie embarquée");
    let interlocuteurs = interlocuteurs_embarques();
    let mut scene = Scene::construire(
        &donnees,
        &interlocuteurs,
        &device,
        &queue,
        harnais.dispositions(),
    )
    .expect("construction de la prairie");
    let position = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let mut camera = CameraOrbitale::nouvelle(position, 4.0);
    camera.definir_cible(position);
    let image = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );

    let verts = pixels_correspondants(&image, |p| {
        p[3] == 255 && p[1] > p[0].saturating_add(20) && p[1] > p[2].saturating_add(20)
    });
    assert!(
        verts > 100,
        "le sol de prairie devrait être vert: {verts} pixels"
    );

    let bande_ciel = &image[..640 * 60 * 4];
    let pixels_jour = bande_ciel
        .chunks_exact(4)
        .filter(|p| p[3] == 255 && p[2] > p[0].saturating_add(30) && p[2] > 120)
        .count();
    assert!(
        pixels_jour > 200,
        "le ciel de prairie devrait être bleu: {pixels_jour} pixels"
    );

    let direction_soleil = Vec3::new(0.5, 0.2, 0.3).normalize();
    let azimut_soleil = (-direction_soleil.x).atan2(-direction_soleil.z);
    let mut camera_soleil = CameraOrbitale::nouvelle(position, 4.0);
    camera_soleil.definir_cible(position);
    camera_soleil.orbiter(azimut_soleil - 0.8, 0.08 - 0.6);
    let image_soleil = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera_soleil,
        &scene.maillages(position, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let bande_soleil = &image_soleil[..640 * 180 * 4];
    let pixels_soleil = pixels_correspondants(bande_soleil, |p| {
        p[3] == 255 && p[0] > 180 && p[1] > 120 && p[2] < 150 && p[0] > p[2].saturating_add(60)
    });
    assert!(
        pixels_soleil > 10,
        "le soleil devrait être visible: {pixels_soleil} pixels chauds"
    );

    scene.mettre_a_jour_vent(0.5);
    let image_vent = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let differences = compter_octets_differents(&image, &image_vent);
    assert!(
        differences > 20,
        "le vent doit modifier le rendu des herbes: {differences} octets"
    );

    let mut zones_actives = vec![false; donnees.pelouses.len()];
    zones_actives[0] = true;
    scene.mettre_a_jour_pelouses(0.5, position, &zones_actives);
    let image_deformation = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let differences = compter_octets_differents(&image_vent, &image_deformation);
    assert!(
        differences > 20,
        "le passage du joueur doit déformer les touffes: {differences} octets"
    );
}

fn les_objets_de_quete_disparaissent_apres_ramassage() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let donnees = analyser_scene(SceneDonnees::prairie_embarquee()).expect("prairie embarquée");
    let interlocuteurs = interlocuteurs_embarques();
    let mut scene = Scene::construire(
        &donnees,
        &interlocuteurs,
        &device,
        &queue,
        harnais.dispositions(),
    )
    .expect("construction de la prairie");
    let position_objet = donnees.objets_quete[0].position;
    let mut camera = CameraOrbitale::nouvelle(position_objet, 1.5);
    camera.definir_cible(position_objet);
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let image_avant = harnais.rendre(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &HashSet::new()),
    );

    scene.synchroniser_objets(&vec![true; donnees.objets_quete.len()]);
    let image_apres = harnais.rendre(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &HashSet::new()),
    );
    assert!(
        compter_octets_differents(&image_avant, &image_apres) > 20,
        "le composant ramassé doit disparaitre du rendu"
    );
}

fn quad_pour_transparence(couleur: [f32; 4], z: f32) -> (Vec<Sommet>, Vec<u16>) {
    let positions = [
        [-1.0, -1.0, z],
        [1.0, -1.0, z],
        [1.0, 1.0, z],
        [-1.0, 1.0, z],
    ];
    let sommets = positions
        .into_iter()
        .map(|position| Sommet::nouveau(position.into(), Vec3::Z, couleur, [0.0, 0.0]))
        .collect();
    (sommets, vec![0, 1, 2, 0, 2, 3])
}

fn la_transparence_melange_les_couleurs() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let (sommets_opaques, indices_opaques) = quad_pour_transparence([1.0, 0.0, 0.0, 1.0], 0.0);
    let opaque = Maillage::nouveau(
        &device,
        &queue,
        harnais.dispositions(),
        &sommets_opaques,
        &indices_opaques,
        None,
    );
    opaque.definir_emission(&queue, true);
    let (sommets_verre, indices_verre) = quad_pour_transparence([0.0, 0.0, 1.0, 0.5], 0.5);
    let verre = Maillage::nouveau(
        &device,
        &queue,
        harnais.dispositions(),
        &sommets_verre,
        &indices_verre,
        None,
    );
    verre.definir_emission(&queue, true);

    let mut camera = CameraOrbitale::nouvelle(Vec3::ZERO, 3.0);
    camera.orbiter(-0.8, -0.6);
    let sans_verre = harnais.rendre(&device, &queue, &camera, &[(&opaque, Mat4::IDENTITY)]);
    let avec_verre = harnais.rendre(
        &device,
        &queue,
        &camera,
        &[(&opaque, Mat4::IDENTITY), (&verre, Mat4::IDENTITY)],
    );
    let index = (180 * 640 + 320) * 4;
    assert_ne!(
        &sans_verre[index..index + 4],
        &avec_verre[index..index + 4],
        "la quad transparente doit modifier le pixel de l'objet opaque"
    );
    let pixel = &avec_verre[index..index + 4];
    assert!(
        pixel[0] > 40 && pixel[2] > 40,
        "le mélange rouge/bleu doit être visible: {pixel:?}"
    );
}

fn le_menu_est_anime_et_rendu() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let donnees =
        analyser_menu(game::menu::MenuDonnees::embarquee()).expect("données du menu embarquées");
    let mut menu = game::menu::Menu::nouveau(&donnees, &device, &queue, harnais.dispositions());
    let camera = CameraOrbitale::nouvelle(menu.cible(), menu.distance_camera());
    let image_avant =
        harnais.rendre_avec_ciel(&device, &queue, &camera, &menu.maillages(), menu.ambiance());
    menu.mettre_a_jour(0.5);
    let image_apres =
        harnais.rendre_avec_ciel(&device, &queue, &camera, &menu.maillages(), menu.ambiance());
    let visibles = image_avant
        .chunks_exact(4)
        .filter(|pixel| pixel[3] > 0)
        .count();
    assert!(visibles > 1000, "le diorama doit être visible");
    assert!(
        compter_octets_differents(&image_avant, &image_apres) > 20,
        "le rotor doit modifier le rendu du menu"
    );
}

fn l_indicateur_quete_est_rendu() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let scene = scene_de_test(&device, &queue, harnais.dispositions());
    let cible = Vec3::new(3.0, 1.55, -1.0);
    let mut camera = CameraOrbitale::nouvelle(cible, 2.5);
    camera.definir_cible(cible);
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let image_visible = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &HashSet::new()),
        scene.ambiance(),
    );
    let image_cachee = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &quete_acceptee_pour_test()),
        scene.ambiance(),
    );
    let differences = compter_octets_differents(&image_visible, &image_cachee);
    assert!(
        differences > 20,
        "l’indicateur de quête doit modifier le rendu: {differences} octets"
    );
}

fn les_indicateurs_d_objectif_sont_rendus() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let mut scene = scene_de_test(&device, &queue, harnais.dispositions());
    let position = Vec3::new(3.0, 0.0, -1.0);
    let cible = position + Vec3::Y * 1.55;
    let mut camera = CameraOrbitale::nouvelle(cible, 2.5);
    camera.definir_cible(cible);
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let ids = quete_acceptee_pour_test();
    let image_sans_indicateur = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );

    let objectif = ObjectifQuete {
        quete: "poursuite_rebelle".to_owned(),
        position,
        terminee: false,
        cible_au_sol: false,
        index_objet: None,
    };
    scene.synchroniser_objectifs(vec![objectif.clone()]);
    let image_fleche = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    assert!(
        compter_octets_differents(&image_sans_indicateur, &image_fleche) > 20,
        "la flèche d’objectif doit modifier le rendu"
    );

    scene.synchroniser_objectifs(vec![ObjectifQuete {
        terminee: true,
        ..objectif
    }]);
    let image_coche = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    assert!(
        compter_octets_differents(&image_fleche, &image_coche) > 20,
        "la coche de fin doit remplacer la flèche"
    );
}

fn les_fleches_d_objets_sont_toutes_assemblees() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let donnees = analyser_scene(SceneDonnees::prairie_embarquee()).expect("prairie");
    let mut scene = scene_prairie_de_test(&device, &queue, harnais.dispositions());
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let ids = HashSet::new();
    let nombre_sans_objectifs = scene.maillages(position_joueur, &ids).len();
    let objectifs: Vec<ObjectifQuete> = donnees
        .objets_quete
        .iter()
        .enumerate()
        .map(|(index, objet)| ObjectifQuete {
            quete: objet.quete.clone(),
            position: objet.position,
            terminee: false,
            cible_au_sol: true,
            index_objet: Some(index),
        })
        .collect();
    scene.synchroniser_objectifs(objectifs.clone());
    assert_eq!(
        scene.maillages(position_joueur, &ids).len(),
        nombre_sans_objectifs + donnees.objets_quete.len()
    );
    scene.synchroniser_objectifs(Vec::new());
    let cible = (objectifs[0].position + objectifs[1].position) * 0.5 + Vec3::Y * 0.45;
    let mut camera = CameraOrbitale::nouvelle(cible, 4.0);
    camera.definir_cible(cible);
    let image_sans = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );

    scene.synchroniser_objectifs(vec![objectifs[0].clone()]);
    let image_premiere = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    scene.synchroniser_objectifs(vec![objectifs[1].clone()]);
    let image_seconde = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    scene.synchroniser_objectifs(objectifs[..2].to_vec());
    let image_toutes = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );

    assert_eq!(
        scene.maillages(position_joueur, &ids).len(),
        nombre_sans_objectifs + 2,
        "chaque objet au sol doit avoir sa propre flèche"
    );
    assert!(compter_octets_differents(&image_sans, &image_premiere) > 20);
    assert!(compter_octets_differents(&image_sans, &image_seconde) > 20);
    assert!(
        compter_octets_differents(&image_seconde, &image_toutes) > 20,
        "la première flèche doit rester visible avec la seconde"
    );
}

fn les_traces_et_le_scan_sont_rendus() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let harnais = HarnaisOffscreen::nouveau(&device);
    let donnees = analyser_scene(SceneDonnees::embarquee()).expect("scène embarquée");
    let position_trace = donnees.traces_poursuite[0].position;
    let mut scene = scene_de_test(&device, &queue, harnais.dispositions());
    let cible = position_trace + Vec3::Y * 0.7;
    let mut camera = CameraOrbitale::nouvelle(cible, 3.0);
    camera.definir_cible(cible);
    let position_joueur = Vec3::new(0.0, DEMI_HAUTEUR_PERSONNAGE, 0.0);
    let ids = HashSet::new();
    let image_masquee = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );

    scene.synchroniser_traces(&[true, false]);
    let image_trace = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    assert!(
        compter_octets_differents(&image_masquee, &image_trace) > 20,
        "les particules de la trace doivent être visibles"
    );

    scene.synchroniser_scan(Some(ScanPoursuite {
        quete: "poursuite_rebelle".to_owned(),
        trace: "trace_rebelle_1".to_owned(),
        position_depart: position_joueur,
        temps: 0.9,
        source: game::simulation::SourceScan::ToucheE,
    }));
    let image_scan = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    assert!(
        compter_octets_differents(&image_trace, &image_scan) > 20,
        "l’anneau de scan doit modifier le rendu"
    );

    scene.synchroniser_traces(&[false, false]);
    scene.synchroniser_scan(None);
    let image_apres_analyse = harnais.rendre_avec_ciel(
        &device,
        &queue,
        &camera,
        &scene.maillages(position_joueur, &ids),
        scene.ambiance(),
    );
    assert!(
        compter_octets_differents(&image_trace, &image_apres_analyse) > 20,
        "la trace analysée doit disparaitre du rendu"
    );
}

fn main() {
    le_personnage_est_rendu_au_centre_de_l_ecran();
    println!("rendu: personnage au centre — ok");
    le_personnage_change_de_pose_avec_les_rotations();
    println!("rendu: rotation des pièces — ok");
    le_rebelle_change_de_position_visuellement();
    println!("rendu: déplacement du rebelle — ok");
    le_cube_gltf_est_rendu_avec_sa_couleur_de_base();
    println!("rendu: cube glTF — ok");
    le_modele_texture_affiche_ses_quatre_couleurs();
    println!("rendu: texture 4 couleurs — ok");
    la_voiture_affiche_ses_neons_emissifs();
    println!("rendu: voiture carbone et néons — ok");
    le_ciel_etoile_et_les_neons_sont_rendus();
    println!("rendu: ciel étoilé et néons — ok");
    la_prairie_est_rendue();
    println!("rendu: prairie et soleil — ok");
    les_objets_de_quete_disparaissent_apres_ramassage();
    println!("rendu: objets de quête — ok");
    la_transparence_melange_les_couleurs();
    println!("rendu: transparence — ok");
    l_indicateur_quete_est_rendu();
    println!("rendu: indicateur de quête — ok");
    les_indicateurs_d_objectif_sont_rendus();
    println!("rendu: indicateurs d’objectif — ok");
    les_fleches_d_objets_sont_toutes_assemblees();
    println!("rendu: flèches de tous les objets — ok");
    les_traces_et_le_scan_sont_rendus();
    println!("rendu: traces et scan — ok");
    le_menu_est_anime_et_rendu();
    println!("rendu: menu animé et bulle — ok");
}

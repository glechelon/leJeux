//! Rendu headless de la pile egui utilisée par `graphique::interface` :
//! un texte déclaré produit des pixels visibles. (InterfaceEcran elle-même
//! exige une fenêtre winit ; la passe egui se valide ici sans fenêtre.)

const LARGEUR: u32 = 320;
const HAUTEUR: u32 = 180;

// L'instance est rendue par la valeur de retour : si elle est droppée
// pendant que le device vit, le loader Vulkan décharge les pilotes et le
// rendu suivant saute dans du code unmappé (segfault, observé sous WSLg).
async fn creer_device() -> (wgpu::Instance, wgpu::Device, wgpu::Queue) {
    let description = wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        flags: wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER,
        ..Default::default()
    };
    let instance = wgpu::Instance::new(&description);
    let adaptateur = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await
        .expect("adaptateur test");
    let (device, queue) = adaptateur
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .expect("device test");
    (instance, device, queue)
}

fn un_texte_est_peint_par_egui() {
    let (_instance, device, queue) = pollster::block_on(creer_device());
    let mut peintre = egui_wgpu::Renderer::new(
        &device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        egui_wgpu::RendererOptions {
            msaa_samples: 1,
            depth_stencil_format: None,
            dithering: false,
            predictable_texture_filtering: false,
        },
    );
    let contexte = egui::Context::default();
    let entrees = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(LARGEUR as f32, HAUTEUR as f32),
        )),
        time: Some(0.0),
        ..Default::default()
    };
    let sortie_entrees = egui::RawInput {
        screen_rect: entrees.screen_rect,
        time: Some(0.5),
        ..Default::default()
    };
    // egui 0.33 : une fenêtre flottante ne peint pas à la frame de sa
    // première déclaration (état + animation d'apparition). On la déclare
    // donc une frame d'avance, et on charge ses deltas d'atlas de fontes.
    let affichage = |ctx: &egui::Context| {
        egui::Window::new("Assistant")
            .anchor(egui::Align2::LEFT_BOTTOM, [12.0, -12.0])
            .show(ctx, |ui| {
                ui.label("message de test");
            });
    };
    let chauffe = contexte.run(entrees.clone(), affichage);
    for (id, delta) in &chauffe.textures_delta.set {
        peintre.update_texture(&device, &queue, *id, delta);
    }
    let sortie = contexte.run(sortie_entrees, affichage);
    assert!(
        !sortie.shapes.is_empty(),
        "egui produit des formes pour un label"
    );
    for (id, delta) in &sortie.textures_delta.set {
        peintre.update_texture(&device, &queue, *id, delta);
    }
    let peintures = contexte.tessellate(sortie.shapes, sortie.pixels_per_point);
    let ecran = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [LARGEUR, HAUTEUR],
        pixels_per_point: sortie.pixels_per_point,
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texture test egui"),
        size: wgpu::Extent3d {
            width: LARGEUR,
            height: HAUTEUR,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let vue = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encodeur = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    peintre.update_buffers(&device, &queue, &mut encodeur, &peintures, &ecran);
    {
        let mut passe = encodeur
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("passe test egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &vue,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            })
            .forget_lifetime();
        peintre.render(&mut passe, &peintures, &ecran);
    }

    let pas_ligne = (LARGEUR * 4).next_multiple_of(256);
    let tampon = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("lecture test egui"),
        size: (pas_ligne * HAUTEUR) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encodeur.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &tampon,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(pas_ligne),
                rows_per_image: Some(HAUTEUR),
            },
        },
        wgpu::Extent3d {
            width: LARGEUR,
            height: HAUTEUR,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encodeur.finish()]);
    let tranche = tampon.slice(..);
    tranche.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll test egui");
    let pixels = tranche.get_mapped_range().to_vec();
    tampon.unmap();

    let pixels_clairs = pixels
        .chunks_exact(4)
        .filter(|p| p[0] > 128 && p[1] > 128 && p[2] > 128)
        .count();
    assert!(
        pixels_clairs > 100,
        "le texte doit éclairer des pixels, obtenus: {pixels_clairs}"
    );
}

fn main() {
    un_texte_est_peint_par_egui();
    println!("interface_rendu: ok");
}

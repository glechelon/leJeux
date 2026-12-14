use winit::event::WindowEvent;
use winit::window::Window;

pub struct InterfaceEcran {
    contexte: egui::Context,
    etat: egui_winit::State,
    peintre: egui_wgpu::Renderer,
}

impl InterfaceEcran {
    pub fn nouveau(device: &wgpu::Device, format: wgpu::TextureFormat, fenetre: &Window) -> Self {
        let contexte = egui::Context::default();
        let etat = egui_winit::State::new(
            contexte.clone(),
            egui::ViewportId::ROOT,
            fenetre,
            Some(fenetre.scale_factor() as f32),
            None,
            None,
        );
        let peintre = egui_wgpu::Renderer::new(
            device,
            format,
            egui_wgpu::RendererOptions {
                msaa_samples: 1,
                depth_stencil_format: None,
                dithering: true,
                predictable_texture_filtering: false,
            },
        );
        Self {
            contexte,
            etat,
            peintre,
        }
    }

    pub fn gerer_evenement(
        &mut self,
        fenetre: &Window,
        evenement: &WindowEvent,
    ) -> egui_winit::EventResponse {
        self.etat.on_window_event(fenetre, evenement)
    }

    pub fn afficher(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        fenetre: &Window,
        contenu: impl FnOnce(&egui::Context),
    ) -> (
        Vec<egui::epaint::ClippedPrimitive>,
        egui_wgpu::ScreenDescriptor,
    ) {
        let entrees = self.etat.take_egui_input(fenetre);
        let mut contenu = Some(contenu);
        let sortie = self.contexte.run(entrees, |ctx| {
            if let Some(affichage) = contenu.take() {
                affichage(ctx);
            }
        });
        self.etat
            .handle_platform_output(fenetre, sortie.platform_output);
        for (id, delta) in &sortie.textures_delta.set {
            self.peintre.update_texture(device, queue, *id, delta);
        }
        for id in &sortie.textures_delta.free {
            self.peintre.free_texture(id);
        }
        let taille = fenetre.inner_size();
        let ecran = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [taille.width.max(1), taille.height.max(1)],
            pixels_per_point: sortie.pixels_per_point,
        };
        let peintures = self
            .contexte
            .tessellate(sortie.shapes, sortie.pixels_per_point);
        (peintures, ecran)
    }

    pub fn mettre_a_jour_tampons(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encodeur: &mut wgpu::CommandEncoder,
        peintures: &[egui::epaint::ClippedPrimitive],
        ecran: &egui_wgpu::ScreenDescriptor,
    ) {
        self.peintre
            .update_buffers(device, queue, encodeur, peintures, ecran);
    }

    pub fn peindre(
        &self,
        passe: &mut wgpu::RenderPass<'static>,
        peintures: &[egui::epaint::ClippedPrimitive],
        ecran: &egui_wgpu::ScreenDescriptor,
    ) {
        self.peintre.render(passe, peintures, ecran);
    }
}

#[cfg(test)]
mod tests {
    async fn creer_device() -> (wgpu::Device, wgpu::Queue) {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adaptateur = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .expect("adaptateur test");
        adaptateur
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("device test")
    }

    #[test]
    fn un_texte_est_peint_par_egui() {
        let (device, queue) = pollster::block_on(creer_device());
        const L: u32 = 320;
        const H: u32 = 180;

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
                egui::vec2(L as f32, H as f32),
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
        let chauffe = contexte.run(entrees.clone(), |ctx| {
            egui::Window::new("Assistant")
                .anchor(egui::Align2::LEFT_BOTTOM, [12.0, -12.0])
                .show(ctx, |ui| {
                    ui.label("message de test");
                });
        });
        for (id, delta) in &chauffe.textures_delta.set {
            peintre.update_texture(&device, &queue, *id, delta);
        }
        let sortie = contexte.run(sortie_entrees, |ctx| {
            egui::Window::new("Assistant")
                .anchor(egui::Align2::LEFT_BOTTOM, [12.0, -12.0])
                .show(ctx, |ui| {
                    ui.label("message de test");
                });
        });
        assert!(
            !sortie.shapes.is_empty(),
            "egui produit des formes pour un label"
        );
        for (id, delta) in &sortie.textures_delta.set {
            peintre.update_texture(&device, &queue, *id, delta);
        }
        let peintures = contexte.tessellate(sortie.shapes, sortie.pixels_per_point);
        let ecran = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [L, H],
            pixels_per_point: sortie.pixels_per_point,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("texture test egui"),
            size: wgpu::Extent3d {
                width: L,
                height: H,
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
        let mut encodeur =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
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

        let pas_ligne = (L * 4).next_multiple_of(256);
        let tampon = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lecture test egui"),
            size: (pas_ligne * H) as u64,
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
                    rows_per_image: Some(H),
                },
            },
            wgpu::Extent3d {
                width: L,
                height: H,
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
}

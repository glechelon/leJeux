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

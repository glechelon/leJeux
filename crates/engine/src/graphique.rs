use std::sync::Arc;

use log::info;
use winit::window::Window;

pub struct ContexteGraphique {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl ContexteGraphique {
    pub async fn nouveau(fenetre: Arc<Window>) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());

        let surface = instance
            .create_surface(fenetre.clone())
            .map_err(|e| anyhow::anyhow!("création de la surface: {e}"))?;

        let adaptateur = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| anyhow::anyhow!("aucun adaptateur Vulkan trouvé: {e}"))?;

        let infos = adaptateur.get_info();
        info!("adaptateur sélectionné: {} ({})", infos.name, infos.backend);

        let (device, queue) = adaptateur
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("device principal"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
            })
            .await
            .map_err(|e| anyhow::anyhow!("création du device: {e}"))?;

        let capacites_surface = surface.get_capabilities(&adaptateur);
        let format = capacites_surface
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(capacites_surface.formats[0]);

        let taille = fenetre.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: taille.width.max(1),
            height: taille.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: capacites_surface.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        Ok(Self {
            device,
            queue,
            surface,
            config,
        })
    }

    pub fn redimensionner(&mut self, largeur: u32, hauteur: u32) {
        if largeur > 0 && hauteur > 0 {
            self.config.width = largeur;
            self.config.height = hauteur;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn rendre(&mut self, couleur_fond: [f64; 4]) -> anyhow::Result<()> {
        let image = self
            .surface
            .get_current_texture()
            .map_err(|e| anyhow::anyhow!("récupération de l'image: {e}"))?;
        let vue = image
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encodeur = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("encodeur image"),
            });

        {
            let _passe = encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass fond"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &vue,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: couleur_fond[0],
                            g: couleur_fond[1],
                            b: couleur_fond[2],
                            a: couleur_fond[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            });
        }

        self.queue.submit([encodeur.finish()]);
        image.present();
        Ok(())
    }
}

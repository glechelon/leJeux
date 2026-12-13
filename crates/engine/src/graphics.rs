//! Contexte graphique minimal : device wgpu + surface de fenêtre.
//!
//! Concept clé pour la suite : `wgpu` sépare les notions suivantes —
//!
//! * **Instance** : le contexte global, qui représente l'implémentation
//!   Vulkan (ici, via le pilote du système).
//! * **Adapter** : un GPU physique ou virtuel choisi parmi ceux de
//!   l'Instance (à ce stade WSL2 expose un GPU paravirtualisé ou un
//!   pilote logiciel).
//! * **Device / Queue** : un handle logique sur l'adapter, et la file
//!   d'exécution des commandes GPU.
//! * **Surface** : la zone de rendu associée à la fenêtre de l'OS.
//!   Son `SurfaceConfiguration` décrit le format des pixels et le mode
//!   de présentation (la "swapchain").

use std::sync::Arc;

use log::info;
use winit::window::Window;

/// État GPU possédé par l'application : device, queue et surface configurée.
pub struct GpuContext {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl GpuContext {
    /// Initialise l'instance, choisit un adapter et configure la surface
    /// de `window`. Retourne une erreur explicite si aucun GPU n'est
    /// exploitable — c'est le point de défaillance attendu sous WSL2 si
    /// les pilotes Vulkan sont absents.
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());

        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| anyhow::anyhow!("création de la surface: {e}"))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| anyhow::anyhow!("aucun adapter Vulkan trouvé: {e}"))?;

        let info = adapter.get_info();
        info!("adapter sélectionné: {} ({})", info.name, info.backend);

        let (device, queue) = adapter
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

        let surface_caps = surface.get_capabilities(&adapter);
        // SRGB donne un affichage correct des couleurs calculées en linéaire.
        let format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo, // vsync, jamais de tearing
            alpha_mode: surface_caps.alpha_modes[0],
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

    /// Adapte la surface à une nouvelle taille de fenêtre.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Rend une frame : ici, un simple remplissage de la cible avec
    /// `clear_color` (RGBA, espace linéaire-sRGB). Aucun pipeline de
    /// rendu n'existe encore — c'est le jalon M1.
    pub fn render(&mut self, clear_color: [f64; 4]) -> anyhow::Result<()> {
        let frame = self
            .surface
            .get_current_texture()
            .map_err(|e| anyhow::anyhow!("récupération de la frame: {e}"))?;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("encoder frame"),
            });

        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear_color[0],
                            g: clear_color[1],
                            b: clear_color[2],
                            a: clear_color[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            });
        }

        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(())
    }
}

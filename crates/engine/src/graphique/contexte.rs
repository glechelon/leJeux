use std::sync::Arc;

use bytemuck;
use log::info;
use winit::window::Window;

use super::ciel::Ciel;
use super::contours::{fond_normales, Contours};
use super::lumiere::Ambiance;
use super::pipeline::{dessiner_lots_maillages, Dispositions, RessourcesPipeline, UniformesCamera};
use super::{InterfaceEcran, Maillage};
use crate::camera::CameraOrbitale;

pub struct ContexteGraphique {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    pipeline_transparent: wgpu::RenderPipeline,
    uniformes_camera: wgpu::Buffer,
    groupe_uniformes: wgpu::BindGroup,
    uniformes_lumiere: wgpu::Buffer,
    groupe_lumiere: wgpu::BindGroup,
    ciel: Ciel,
    jour_ciel: bool,
    direction_astre: [f32; 3],
    contours: Contours,
    dispositions: Dispositions,
    fenetre: Arc<Window>,
    interface: Option<InterfaceEcran>,
    fps: Option<f32>,
}

impl ContexteGraphique {
    pub async fn nouveau(fenetre: Arc<Window>) -> anyhow::Result<Self> {
        let (device, queue, surface, config) = initialiser_device(fenetre.clone()).await?;
        let ressources = RessourcesPipeline::nouveau(&device, config.format);
        let contours = Contours::nouveau(&device, config.format, config.width, config.height);
        let interface = InterfaceEcran::nouveau(&device, config.format, &fenetre);
        let ciel = Ciel::nouveau(&device, config.format);

        Ok(Self {
            device,
            queue,
            surface,
            config,
            pipeline: ressources.pipeline,
            pipeline_transparent: ressources.pipeline_transparent,
            uniformes_camera: ressources.uniformes,
            groupe_uniformes: ressources.groupe,
            uniformes_lumiere: ressources.uniformes_lumiere,
            groupe_lumiere: ressources.groupe_lumiere,
            ciel,
            jour_ciel: false,
            direction_astre: [0.0, 1.0, 0.0],
            contours,
            dispositions: ressources.dispositions,
            interface: Some(interface),
            fenetre,
            fps: None,
        })
    }

    pub fn dispositions(&self) -> &Dispositions {
        &self.dispositions
    }

    pub fn definir_ambiance(&mut self, ambiance: &Ambiance) {
        self.jour_ciel = ambiance.jour;
        self.direction_astre = ambiance.direction_astre;
        self.queue.write_buffer(
            &self.uniformes_lumiere,
            0,
            bytemuck::bytes_of(&ambiance.vers_uniformes()),
        );
    }

    pub fn definir_fps(&mut self, fps: Option<f32>) {
        self.fps = fps;
    }

    pub fn interface_mut(&mut self) -> Option<&mut InterfaceEcran> {
        self.interface.as_mut()
    }

    pub fn redimensionner(&mut self, largeur: u32, hauteur: u32) {
        if largeur > 0 && hauteur > 0 {
            self.config.width = largeur;
            self.config.height = hauteur;
            self.surface.configure(&self.device, &self.config);
            self.contours = Contours::nouveau(
                &self.device,
                self.config.format,
                self.config.width,
                self.config.height,
            );
        }
    }

    pub fn presenter(
        &mut self,
        camera: &CameraOrbitale,
        maillages: &[(&Maillage, glam::Mat4)],
        interface_ui: Option<impl FnOnce(&egui::Context)>,
    ) {
        let ratio = self.config.width as f32 / self.config.height as f32;
        self.queue.write_buffer(
            &self.uniformes_camera,
            0,
            bytemuck::bytes_of(&UniformesCamera::depuis(camera, ratio)),
        );
        self.ciel.definir_camera(
            &self.queue,
            camera,
            ratio,
            self.jour_ciel,
            self.direction_astre,
        );
        for (maillage, modele) in maillages {
            maillage.definir_modele(&self.queue, *modele);
        }

        let fps = self.fps;
        let contenu_jeu =
            interface_ui.map(|contenu| Box::new(contenu) as Box<dyn FnOnce(&egui::Context)>);
        let rendu_interface = (contenu_jeu.is_some() || fps.is_some())
            .then(|| {
                self.interface.as_mut().map(|interface| {
                    interface.afficher(&self.device, &self.queue, &self.fenetre, |ctx| {
                        if let Some(contenu) = contenu_jeu {
                            contenu(ctx);
                        }
                        if let Some(fps) = fps {
                            dessiner_fps(ctx, fps);
                        }
                    })
                })
            })
            .flatten();

        let image = match self.recuperer_image() {
            Ok(image) => image,
            Err(wgpu::SurfaceError::Timeout) => return,
            Err(error) => panic!("récupération de l'image: {error}"),
        };
        let vue_couleur = image
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encodeur = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("encodeur image"),
            });

        if let Some((peintures, ecran)) = &rendu_interface {
            self.interface
                .as_mut()
                .expect("interface présente")
                .mettre_a_jour_tampons(&self.device, &self.queue, &mut encodeur, peintures, ecran);
        }

        self.dessiner_maillages(&mut encodeur, maillages, camera.position());
        self.contours.dessiner(&mut encodeur, &vue_couleur);
        if let (Some(interface), Some((peintures, ecran))) =
            (self.interface.as_ref(), &rendu_interface)
        {
            self.dessiner_interface(&mut encodeur, &vue_couleur, interface, peintures, ecran);
        }

        self.queue.submit([encodeur.finish()]);
        image.present();
    }

    fn dessiner_maillages(
        &self,
        encodeur: &mut wgpu::CommandEncoder,
        maillages: &[(&Maillage, glam::Mat4)],
        position_camera: glam::Vec3,
    ) {
        let mut passe = self.demarrer_passe(encodeur);
        self.ciel.dessiner(&mut passe);
        passe.set_bind_group(0, &self.groupe_uniformes, &[]);
        passe.set_bind_group(3, &self.groupe_lumiere, &[]);
        dessiner_lots_maillages(
            &mut passe,
            &self.pipeline,
            &self.pipeline_transparent,
            maillages,
            position_camera,
        );
    }

    fn dessiner_interface(
        &self,
        encodeur: &mut wgpu::CommandEncoder,
        vue_couleur: &wgpu::TextureView,
        interface: &InterfaceEcran,
        peintures: &[egui::epaint::ClippedPrimitive],
        ecran: &egui_wgpu::ScreenDescriptor,
    ) {
        let mut passe = encodeur
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass interface"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: vue_couleur,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            })
            .forget_lifetime();
        interface.peindre(&mut passe, peintures, ecran);
    }

    fn recuperer_image(&self) -> Result<wgpu::SurfaceTexture, wgpu::SurfaceError> {
        self.surface.get_current_texture()
    }

    fn demarrer_passe<'a>(
        &'a self,
        encodeur: &'a mut wgpu::CommandEncoder,
    ) -> wgpu::RenderPass<'a> {
        encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pass principale"),
            color_attachments: &[
                Some(wgpu::RenderPassColorAttachment {
                    view: self.contours.vue_couleur(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(couleur_fond()),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                }),
                Some(wgpu::RenderPassColorAttachment {
                    view: self.contours.vue_normales(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(fond_normales()),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                }),
            ],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.contours.vue_profondeur(),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        })
    }
}

fn dessiner_fps(ctx: &egui::Context, fps: f32) {
    egui::Area::new(egui::Id::new("compteur_fps"))
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .show(ctx, |ui| {
            ui.monospace(format!("{fps:.0} FPS"));
        });
}

fn couleur_fond() -> wgpu::Color {
    wgpu::Color {
        r: 0.05,
        g: 0.06,
        b: 0.09,
        a: 1.0,
    }
}

async fn initialiser_device(
    fenetre: Arc<Window>,
) -> anyhow::Result<(
    wgpu::Device,
    wgpu::Queue,
    wgpu::Surface<'static>,
    wgpu::SurfaceConfiguration,
)> {
    let mut description = wgpu::InstanceDescriptor::default();
    description.flags = description.flags.with_env();
    description.flags |= wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER;
    let instance = wgpu::Instance::new(&description);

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

    let config = configurer_surface(&surface, &adaptateur, &fenetre);
    surface.configure(&device, &config);

    Ok((device, queue, surface, config))
}

fn configurer_surface(
    surface: &wgpu::Surface<'_>,
    adaptateur: &wgpu::Adapter,
    fenetre: &Window,
) -> wgpu::SurfaceConfiguration {
    let capacites = surface.get_capabilities(adaptateur);
    let taille = fenetre.inner_size();

    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: choisir_format(&capacites.formats),
        width: taille.width.max(1),
        height: taille.height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: capacites.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    }
}

fn choisir_format(formats: &[wgpu::TextureFormat]) -> wgpu::TextureFormat {
    formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .unwrap_or(formats[0])
}

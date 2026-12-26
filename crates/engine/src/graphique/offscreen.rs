use glam::Mat4;

use super::ciel::Ciel;
use super::contours::{fond_normales, Contours};
use super::lumiere::Ambiance;
use super::pipeline::{Dispositions, RessourcesPipeline, UniformesCamera};
use super::Maillage;
use crate::camera::CameraOrbitale;

const LARGEUR: u32 = 640;
const HAUTEUR: u32 = 360;

pub struct HarnaisOffscreen {
    ressources: RessourcesPipeline,
    ciel: Ciel,
    contours: Contours,
    vue_couleur: wgpu::TextureView,
}

impl HarnaisOffscreen {
    pub fn nouveau(device: &wgpu::Device) -> Self {
        let ressources = RessourcesPipeline::nouveau(device, wgpu::TextureFormat::Rgba8UnormSrgb);
        let vue_couleur = creer_vue_couleur(device);
        let contours = Contours::nouveau(
            device,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            LARGEUR,
            HAUTEUR,
        );
        Self {
            ciel: Ciel::nouveau(device, wgpu::TextureFormat::Rgba8UnormSrgb),
            ressources,
            contours,
            vue_couleur,
        }
    }

    pub fn dispositions(&self) -> &Dispositions {
        &self.ressources.dispositions
    }

    /// Rendu sans ciel sur fond transparent (comportement des tests
    /// existants), avec l'ambiance par défaut.
    pub fn rendre(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &CameraOrbitale,
        maillages: &[(&Maillage, Mat4)],
    ) -> Vec<u8> {
        self.rendre_interne(device, queue, camera, maillages, None, false)
    }

    /// Rendu avec ciel étoilé et ambiance personnalisée.
    pub fn rendre_avec_ciel(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &CameraOrbitale,
        maillages: &[(&Maillage, Mat4)],
        ambiance: &Ambiance,
    ) -> Vec<u8> {
        self.rendre_interne(device, queue, camera, maillages, Some(ambiance), true)
    }

    fn rendre_interne(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &CameraOrbitale,
        maillages: &[(&Maillage, Mat4)],
        ambiance: Option<&Ambiance>,
        avec_ciel: bool,
    ) -> Vec<u8> {
        let ratio = LARGEUR as f32 / HAUTEUR as f32;
        queue.write_buffer(
            &self.ressources.uniformes,
            0,
            bytemuck::bytes_of(&UniformesCamera::depuis(camera, ratio)),
        );
        if let Some(ambiance) = ambiance {
            queue.write_buffer(
                &self.ressources.uniformes_lumiere,
                0,
                bytemuck::bytes_of(&ambiance.vers_uniformes()),
            );
        }
        let jour = ambiance.map(|ambiance| ambiance.jour).unwrap_or(false);
        let direction_soleil = ambiance
            .map(|ambiance| ambiance.direction_lune)
            .unwrap_or([0.0, 1.0, 0.0]);
        if avec_ciel {
            self.ciel
                .definir_camera(queue, camera, ratio, jour, direction_soleil);
        }
        for (maillage, modele) in maillages {
            maillage.definir_modele(queue, *modele);
        }

        let mut encodeur = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("encodeur offscreen"),
        });
        {
            let mut passe = encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass offscreen"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view: self.contours.vue_couleur(),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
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
            });
            if avec_ciel {
                self.ciel.dessiner(&mut passe);
            }
            passe.set_pipeline(&self.ressources.pipeline);
            passe.set_bind_group(0, &self.ressources.groupe, &[]);
            passe.set_bind_group(3, &self.ressources.groupe_lumiere, &[]);
            for (maillage, _) in maillages {
                passe.set_vertex_buffer(0, maillage.tampon_sommets().slice(..));
                passe.set_index_buffer(
                    maillage.tampon_indices().slice(..),
                    maillage.format_indices(),
                );
                passe.set_bind_group(1, maillage.groupe_modele(), &[]);
                passe.set_bind_group(2, maillage.groupe_texture(), &[]);
                passe.draw_indexed(0..maillage.nombre_indices, 0, 0..1);
            }
        }
        self.contours.dessiner(&mut encodeur, &self.vue_couleur);

        let tampon_lecture = self.copier_pixels(device, &mut encodeur);
        queue.submit([encodeur.finish()]);
        lire_pixels(device, &tampon_lecture)
    }

    fn copier_pixels(
        &self,
        device: &wgpu::Device,
        encodeur: &mut wgpu::CommandEncoder,
    ) -> wgpu::Buffer {
        let octets_par_ligne = (LARGEUR * 4).next_multiple_of(256);
        let tampon = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lecture offscreen"),
            size: (octets_par_ligne * HAUTEUR) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encodeur.copy_texture_to_buffer(
            self.vue_couleur.texture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &tampon,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(octets_par_ligne),
                    rows_per_image: Some(HAUTEUR),
                },
            },
            wgpu::Extent3d {
                width: LARGEUR,
                height: HAUTEUR,
                depth_or_array_layers: 1,
            },
        );
        tampon
    }
}

fn creer_vue_couleur(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("couleur offscreen"),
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
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn lire_pixels(device: &wgpu::Device, tampon: &wgpu::Buffer) -> Vec<u8> {
    let tranche = tampon.slice(..);
    tranche.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll offscreen");
    let donnees = tranche.get_mapped_range().to_vec();
    tampon.unmap();
    donnees
}

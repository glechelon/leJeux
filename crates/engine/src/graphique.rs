use std::borrow::Cow;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use log::info;
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::camera::CameraOrbitale;

const SHADERS: &str = r#"
struct UniformesCamera {
    vue: mat4x4<f32>,
    projection: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> camera: UniformesCamera;

struct SortieVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) couleur: vec4<f32>,
    @location(1) normale: vec3<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normale: vec3<f32>,
    @location(2) couleur: vec4<f32>,
) -> SortieVertex {
    var sortie: SortieVertex;
    sortie.position = camera.projection * camera.vue * vec4<f32>(position, 1.0);
    sortie.couleur = couleur;
    sortie.normale = normale;
    return sortie;
}

@fragment
fn fs_main(entree: SortieVertex) -> @location(0) vec4<f32> {
    let direction_lumiere = normalize(vec3<f32>(0.5, 1.0, 0.3));
    let intensite = max(dot(normalize(entree.normale), direction_lumiere), 0.15);
    return vec4<f32>(entree.couleur.rgb * intensite, entree.couleur.a);
}
"#;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Sommet {
    pub position: [f32; 3],
    pub normale: [f32; 3],
    pub couleur: [f32; 4],
}

impl Sommet {
    pub fn nouveau(position: glam::Vec3, normale: glam::Vec3, couleur: [f32; 4]) -> Self {
        Self {
            position: position.to_array(),
            normale: normale.to_array(),
            couleur,
        }
    }

    fn disposition() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Sommet>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 12,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 24,
                    shader_location: 2,
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct UniformesCamera {
    vue: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
}

impl UniformesCamera {
    fn depuis(camera: &CameraOrbitale, ratio: f32) -> Self {
        Self {
            vue: camera.matrice_vue().to_cols_array_2d(),
            projection: camera.matrice_projection(ratio).to_cols_array_2d(),
        }
    }
}

pub struct Maillage {
    sommets: wgpu::Buffer,
    indices: wgpu::Buffer,
    pub nombre_indices: u32,
}

impl Maillage {
    pub fn nouveau(device: &wgpu::Device, sommets: &[Sommet], indices: &[u16]) -> Self {
        Self {
            sommets: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("sommets"),
                contents: bytemuck::cast_slice(sommets),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("indices"),
                contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            nombre_indices: indices.len() as u32,
        }
    }
}

pub struct ContexteGraphique {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    uniformes_camera: wgpu::Buffer,
    groupe_uniformes: wgpu::BindGroup,
    vue_profondeur: wgpu::TextureView,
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

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shaders"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADERS)),
        });

        let disposition_uniformes = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("uniformes caméra"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<UniformesCamera>() as u64,
                        ),
                    },
                    count: None,
                }],
            },
        );

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline"),
            bind_group_layouts: &[&disposition_uniformes],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pipeline M1"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Sommet::disposition()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let uniformes_camera = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("uniformes caméra"),
                contents: bytemuck::bytes_of(&UniformesCamera {
                    vue: Mat4::IDENTITY.to_cols_array_2d(),
                    projection: Mat4::IDENTITY.to_cols_array_2d(),
                }),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            },
        );

        let groupe_uniformes = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupe uniformes"),
            layout: &disposition_uniformes,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes_camera.as_entire_binding(),
            }],
        });

        let vue_profondeur = creer_vue_profondeur(&device, &config);

        Ok(Self {
            device,
            queue,
            surface,
            config,
            pipeline,
            uniformes_camera,
            groupe_uniformes,
            vue_profondeur,
        })
    }

    pub fn redimensionner(&mut self, largeur: u32, hauteur: u32) {
        if largeur > 0 && hauteur > 0 {
            self.config.width = largeur;
            self.config.height = hauteur;
            self.surface.configure(&self.device, &self.config);
            self.vue_profondeur = creer_vue_profondeur(&self.device, &self.config);
        }
    }

    pub fn rendre(&mut self, camera: &CameraOrbitale, maillages: &[&Maillage]) {
        let ratio = self.config.width as f32 / self.config.height as f32;
        self.queue.write_buffer(
            &self.uniformes_camera,
            0,
            bytemuck::bytes_of(&UniformesCamera::depuis(camera, ratio)),
        );

        let image = self
            .surface
            .get_current_texture()
            .map_err(|e| anyhow::anyhow!("récupération de l'image: {e}"))
            .expect("récupération de l'image");
        let vue_couleur = image
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encodeur = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("encodeur image"),
            });

        {
            let mut passe =
                encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("pass principale"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &vue_couleur,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.05,
                                g: 0.06,
                                b: 0.09,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    depth_stencil_attachment: Some(
                        wgpu::RenderPassDepthStencilAttachment {
                            view: &self.vue_profondeur,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(1.0),
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        },
                    ),
                    ..Default::default()
                });

            passe.set_pipeline(&self.pipeline);
            passe.set_bind_group(0, &self.groupe_uniformes, &[]);
            for maillage in maillages {
                passe.set_vertex_buffer(0, maillage.sommets.slice(..));
                passe.set_index_buffer(
                    maillage.indices.slice(..),
                    wgpu::IndexFormat::Uint16,
                );
                passe.draw_indexed(0..maillage.nombre_indices, 0, 0..1);
            }
        }

        self.queue.submit([encodeur.finish()]);
        image.present();
    }
}

fn creer_vue_profondeur(
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texture de profondeur"),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

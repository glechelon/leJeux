use std::borrow::Cow;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use wgpu::util::DeviceExt;

use super::maillage::Sommet;
use crate::camera::CameraOrbitale;

const SHADERS: &str = r#"
struct UniformesCamera {
    vue: mat4x4<f32>,
    projection: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> camera: UniformesCamera;

@group(1) @binding(0) var<uniform> modele: mat4x4<f32>;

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
    sortie.position = camera.projection * camera.vue * modele * vec4<f32>(position, 1.0);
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
pub(crate) struct UniformesCamera {
    vue: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
}

impl UniformesCamera {
    pub(crate) fn depuis(camera: &CameraOrbitale, ratio: f32) -> Self {
        Self {
            vue: camera.matrice_vue().to_cols_array_2d(),
            projection: camera.matrice_projection(ratio).to_cols_array_2d(),
        }
    }

    fn identite() -> Self {
        Self {
            vue: Mat4::IDENTITY.to_cols_array_2d(),
            projection: Mat4::IDENTITY.to_cols_array_2d(),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub(crate) struct UniformesModele {
    pub modele: [[f32; 4]; 4],
}

pub(crate) struct RessourcesPipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub uniformes: wgpu::Buffer,
    pub groupe: wgpu::BindGroup,
    pub disposition_modele: wgpu::BindGroupLayout,
}

impl RessourcesPipeline {
    pub(crate) fn nouveau(device: &wgpu::Device, format_cible: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shaders"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADERS)),
        });

        let uniformes = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniformes caméra"),
            contents: bytemuck::bytes_of(&UniformesCamera::identite()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let disposition_uniformes = Self::disposition_uniformes(device);
        let groupe = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupe uniformes"),
            layout: &disposition_uniformes,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes.as_entire_binding(),
            }],
        });

        let disposition_modele =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("matrice modèle"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<UniformesModele>() as u64,
                        ),
                    },
                    count: None,
                }],
            });

        let pipeline = Self::pipeline(
            device,
            &module,
            format_cible,
            &disposition_uniformes,
            &disposition_modele,
        );

        Self {
            pipeline,
            uniformes,
            groupe,
            disposition_modele,
        }
    }

    fn disposition_uniformes(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("uniformes caméra"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<UniformesCamera>() as u64
                    ),
                },
                count: None,
            }],
        })
    }

    fn pipeline(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        format_cible: wgpu::TextureFormat,
        disposition_uniformes: &wgpu::BindGroupLayout,
        disposition_modele: &wgpu::BindGroupLayout,
    ) -> wgpu::RenderPipeline {
        let disposition_pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline"),
            bind_group_layouts: &[disposition_uniformes, disposition_modele],
            push_constant_ranges: &[],
        });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pipeline M1"),
            layout: Some(&disposition_pipeline),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Sommet::disposition()],
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: format_cible,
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
        })
    }
}

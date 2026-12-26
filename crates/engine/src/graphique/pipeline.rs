use std::borrow::Cow;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use wgpu::util::DeviceExt;

use super::maillage::Sommet;
use crate::camera::CameraOrbitale;

pub(crate) const FORMAT_NORMALES: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

const SHADERS: &str = r#"
struct UniformesCamera {
    vue: mat4x4<f32>,
    projection: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> camera: UniformesCamera;

struct UniformesModele {
    modele: mat4x4<f32>,
    emission: f32,
    contour: f32,
};
@group(1) @binding(0) var<uniform> modele_uniformes: UniformesModele;

@group(2) @binding(0) var couleur_texture: texture_2d<f32>;
@group(2) @binding(1) var couleur_echantillon: sampler;

struct LumierePonctuelle {
    position_rayon: vec4<f32>,
    couleur_intensite: vec4<f32>,
};

struct UniformesLumiere {
    ambiant: vec4<f32>,
    direction_astre: vec4<f32>,
    couleur_astre: vec4<f32>,
    nombre: u32,
    ponctuelles: array<LumierePonctuelle, 8>,
};
@group(3) @binding(0) var<uniform> lumiere: UniformesLumiere;

struct SortieVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) couleur: vec4<f32>,
    @location(1) normale: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) position_monde: vec3<f32>,
    @location(4) emission: f32,
    @location(5) contour: f32,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normale: vec3<f32>,
    @location(2) couleur: vec4<f32>,
    @location(3) uv: vec2<f32>,
) -> SortieVertex {
    var sortie: SortieVertex;
    let monde = modele_uniformes.modele * vec4<f32>(position, 1.0);
    sortie.position = camera.projection * camera.vue * monde;
    sortie.couleur = couleur;
    sortie.normale = normalize((modele_uniformes.modele * vec4<f32>(normale, 0.0)).xyz);
    sortie.uv = uv;
    sortie.position_monde = monde.xyz;
    sortie.emission = modele_uniformes.emission;
    sortie.contour = modele_uniformes.contour;
    return sortie;
}

fn contribution_ponctuelle(
    lampe: LumierePonctuelle,
    point: vec3<f32>,
    normale: vec3<f32>,
) -> vec3<f32> {
    let delta = lampe.position_rayon.xyz - point;
    let distance = length(delta);
    let attenuation = max(1.0 - distance / lampe.position_rayon.w, 0.0);
    let angle = max(dot(normale, delta / max(distance, 0.0001)), 0.0);
    return lampe.couleur_intensite.rgb
        * lampe.couleur_intensite.a
        * attenuation
        * attenuation
        * angle;
}

struct SortieFragment {
    @location(0) couleur: vec4<f32>,
    @location(1) normale: vec4<f32>,
};

fn palier(valeur: f32) -> f32 {
    if valeur < 0.3 {
        return 0.35;
    }
    if valeur < 0.65 {
        return 0.7;
    }
    return 1.0;
}

fn appliquer_paliers(couleur_base: vec3<f32>, illumination: vec3<f32>) -> vec3<f32> {
    let luminance = dot(illumination, vec3<f32>(0.2126, 0.7152, 0.0722));
    let facteur = palier(luminance) / max(luminance, 0.0001);
    return couleur_base * illumination * facteur;
}

@fragment
fn fs_main(entree: SortieVertex) -> SortieFragment {
    let base = textureSample(couleur_texture, couleur_echantillon, entree.uv);
    let couleur_base = base.rgb * entree.couleur.rgb;
    let alpha = base.a * entree.couleur.a;
    var sortie: SortieFragment;
    sortie.normale = vec4<f32>(0.5, 0.5, 0.5, 0.0);
    if entree.emission > 0.5 {
        sortie.couleur = vec4<f32>(couleur_base, alpha);
        return sortie;
    }
    let normale = normalize(entree.normale);
    var illumination = lumiere.ambiant.rgb;
    illumination += lumiere.couleur_astre.rgb
        * max(dot(normale, normalize(lumiere.direction_astre.xyz)), 0.0);
    for (var i = 0u; i < lumiere.nombre; i = i + 1u) {
        illumination += contribution_ponctuelle(
            lumiere.ponctuelles[i],
            entree.position_monde,
            normale,
        );
    }
    sortie.couleur = vec4<f32>(appliquer_paliers(couleur_base, illumination), alpha);
    sortie.normale = vec4<f32>(normale * 0.5 + vec3<f32>(0.5), entree.contour);
    return sortie;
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
    pub emission: f32,
    pub contour: f32,
    pub _remplissage: [f32; 2],
}

impl UniformesModele {
    pub(crate) fn identite() -> Self {
        Self {
            modele: Mat4::IDENTITY.to_cols_array_2d(),
            emission: 0.0,
            contour: 1.0,
            _remplissage: [0.0; 2],
        }
    }
}

pub struct Dispositions {
    pub modele: wgpu::BindGroupLayout,
    pub texture: wgpu::BindGroupLayout,
}

pub(crate) struct RessourcesPipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub uniformes: wgpu::Buffer,
    pub groupe: wgpu::BindGroup,
    pub uniformes_lumiere: wgpu::Buffer,
    pub groupe_lumiere: wgpu::BindGroup,
    pub dispositions: Dispositions,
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

        let uniformes_lumiere = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniformes lumiere"),
            contents: bytemuck::bytes_of(&super::lumiere::Ambiance::defaut().vers_uniformes()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let disposition_lumiere =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uniformes lumiere"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<
                            super::lumiere::UniformesLumiere,
                        >() as u64),
                    },
                    count: None,
                }],
            });
        let groupe_lumiere = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupe lumiere"),
            layout: &disposition_lumiere,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes_lumiere.as_entire_binding(),
            }],
        });

        let disposition_texture =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("texture couleur"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let pipeline = Self::pipeline(
            device,
            &module,
            format_cible,
            &disposition_uniformes,
            &disposition_modele,
            &disposition_texture,
            &disposition_lumiere,
        );

        Self {
            pipeline,
            uniformes,
            groupe,
            uniformes_lumiere,
            groupe_lumiere,
            dispositions: Dispositions {
                modele: disposition_modele,
                texture: disposition_texture,
            },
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
        disposition_texture: &wgpu::BindGroupLayout,
        disposition_lumiere: &wgpu::BindGroupLayout,
    ) -> wgpu::RenderPipeline {
        let disposition_pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline"),
            bind_group_layouts: &[
                disposition_uniformes,
                disposition_modele,
                disposition_texture,
                disposition_lumiere,
            ],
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
                targets: &[
                    Some(wgpu::ColorTargetState {
                        format: format_cible,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    }),
                    Some(wgpu::ColorTargetState {
                        format: FORMAT_NORMALES,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    }),
                ],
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

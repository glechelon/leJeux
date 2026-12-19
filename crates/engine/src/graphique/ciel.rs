//! Ciel de fond : triangle plein écran dessiné en premier dans la passe.
//! Le fragment reconstruit la direction du rayon de vue par pixel via
//! l'inverse de la matrice vue-projection, puis dessine un dégradé de
//! nuit et des étoiles procédurales (hash sur une grille 3D de la
//! direction). Aucun asset, aucune écriture de profondeur.

use std::borrow::Cow;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::pipeline::FORMAT_NORMALES;
use crate::camera::CameraOrbitale;

const SHADERS: &str = r#"
struct UniformesCiel {
    inverse_vue_projection: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> ciel: UniformesCiel;

struct SortieCiel {
    @builtin(position) position: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_ciel(@builtin(vertex_index) index: u32) -> SortieCiel {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var sortie: SortieCiel;
    sortie.position = vec4<f32>(positions[index], 1.0, 1.0);
    sortie.ndc = positions[index];
    return sortie;
}

fn hash31(p: vec3<f32>) -> f32 {
    var p3 = fract(p * 0.1031);
    let d = dot(p3, p3.yzx + vec3<f32>(33.33));
    p3 += vec3<f32>(d);
    return fract((p3.x + p3.y) * p3.z);
}

fn etoiles(direction: vec3<f32>) -> vec3<f32> {
    let coord = direction * 240.0;
    let cellule = floor(coord);
    let alea = hash31(cellule);
    if alea < 0.94 {
        return vec3<f32>(0.0);
    }
    // L'étoile est placée angulairement sur la sphère : sa direction est
    // normalisée, la distance est donc un angle (en corde entre unités).
    let position_etoile = cellule + vec3<f32>(
        hash31(cellule + vec3<f32>(1.7)),
        hash31(cellule + vec3<f32>(3.1)),
        hash31(cellule + vec3<f32>(5.3)),
    );
    let distance = length(direction - normalize(position_etoile));
    let brillance = (alea - 0.94) / 0.06;
    let taille = mix(0.75, 1.35, hash31(cellule + vec3<f32>(4.2)));
    let rayon = max(fwidth(distance) * 1.5, 0.0008) * taille;
    let point = (1.0 - smoothstep(rayon, rayon * 2.5, distance)) * brillance;
    let halo = (1.0 - smoothstep(rayon, rayon * 5.0, distance)) * 0.12 * brillance;
    let teinte = mix(
        vec3<f32>(0.7, 0.8, 1.0),
        vec3<f32>(1.0, 0.9, 0.7),
        hash31(cellule + vec3<f32>(9.2)),
    );
    return teinte * (point + halo);
}

struct SortieFragmentCiel {
    @location(0) couleur: vec4<f32>,
    @location(1) normale: vec4<f32>,
};

@fragment
fn fs_ciel(entree: SortieCiel) -> SortieFragmentCiel {
    let proche = ciel.inverse_vue_projection * vec4<f32>(entree.ndc, 0.0, 1.0);
    let loin = ciel.inverse_vue_projection * vec4<f32>(entree.ndc, 1.0, 1.0);
    let direction = normalize(loin.xyz / loin.w - proche.xyz / proche.w);

    // Valeurs LINÉAIRES : la cible sRGB les éclaircit à l'affichage,
    // des valeurs sombres mais pas noires pour une nuit étoilée.
    let horizon = vec3<f32>(0.012, 0.016,  0.035);
    let zenith = vec3<f32>(0.002, 0.002, 0.006);
    var couleur = mix(horizon, zenith, clamp(direction.y, 0.0, 1.0));

    let visibilite = smoothstep(0.0, 0.15, direction.y);
    couleur += etoiles(direction) * visibilite;
    var sortie: SortieFragmentCiel;
    sortie.couleur = vec4<f32>(couleur, 1.0);
    sortie.normale = vec4<f32>(0.5, 0.5, 0.5, 0.0);
    return sortie;
}
"#;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct UniformesCiel {
    inverse_vue_projection: [[f32; 4]; 4],
}

pub(crate) struct Ciel {
    pipeline: wgpu::RenderPipeline,
    uniformes: wgpu::Buffer,
    groupe: wgpu::BindGroup,
}

impl Ciel {
    pub(crate) fn nouveau(device: &wgpu::Device, format_cible: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader ciel"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADERS)),
        });

        let uniformes = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniformes ciel"),
            contents: bytemuck::bytes_of(&UniformesCiel {
                inverse_vue_projection: glam::Mat4::IDENTITY.to_cols_array_2d(),
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let disposition = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("uniformes ciel"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<UniformesCiel>() as u64
                    ),
                },
                count: None,
            }],
        });
        let groupe = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupe ciel"),
            layout: &disposition,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes.as_entire_binding(),
            }],
        });

        let disposition_pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline ciel"),
            bind_group_layouts: &[&disposition],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pipeline ciel"),
            layout: Some(&disposition_pipeline),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_ciel"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_ciel"),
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
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            uniformes,
            groupe,
        }
    }

    pub(crate) fn definir_camera(&self, queue: &wgpu::Queue, camera: &CameraOrbitale, ratio: f32) {
        let vue_projection = camera.matrice_projection(ratio) * camera.matrice_vue();
        let uniformes = UniformesCiel {
            inverse_vue_projection: vue_projection.inverse().to_cols_array_2d(),
        };
        queue.write_buffer(&self.uniformes, 0, bytemuck::bytes_of(&uniformes));
    }

    pub(crate) fn dessiner<'a>(&self, passe: &mut wgpu::RenderPass<'a>) {
        passe.set_pipeline(&self.pipeline);
        passe.set_bind_group(0, &self.groupe, &[]);
        passe.draw(0..3, 0..1);
    }
}

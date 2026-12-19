//! Post-traitement des contours à partir des normales et de la profondeur.

use std::borrow::Cow;

use super::pipeline::FORMAT_NORMALES;

const SHADERS: &str = r#"
@group(0) @binding(0) var couleur_image: texture_2d<f32>;
@group(0) @binding(1) var normales_image: texture_2d<f32>;
@group(0) @binding(2) var profondeur_image: texture_depth_2d;

struct EntreeContours {
    @builtin(position) position: vec4<f32>,
};

@vertex
fn vs_contours(@builtin(vertex_index) index: u32) -> EntreeContours {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var sortie: EntreeContours;
    sortie.position = vec4<f32>(positions[index], 1.0, 1.0);
    return sortie;
}

fn coord_voisine(coord: vec2<i32>, offset: vec2<i32>) -> vec2<i32> {
    let dimensions = vec2<i32>(textureDimensions(couleur_image));
    return clamp(coord + offset, vec2<i32>(0), dimensions - vec2<i32>(1));
}

fn est_contour(
    centre: vec4<f32>,
    profondeur_centre: f32,
    coord: vec2<i32>,
    offset: vec2<i32>,
) -> bool {
    if centre.a < 0.5 {
        return false;
    }
    let coord_voisin = coord_voisine(coord, offset);
    let voisin = textureLoad(normales_image, coord_voisin, 0);
    let profondeur_voisin = textureLoad(profondeur_image, coord_voisin, 0);
    if voisin.a < 0.5 {
        return profondeur_voisin > 0.999999;
    }
    let normale_centre = normalize(centre.xyz * 2.0 - vec3<f32>(1.0));
    let normale_voisin = normalize(voisin.xyz * 2.0 - vec3<f32>(1.0));
    let normale_change = dot(normale_centre, normale_voisin) < 0.55;
    let profondeur_change = abs(profondeur_centre - profondeur_voisin) > 0.0008;
    return normale_change || profondeur_change;
}

@fragment
fn fs_contours(entree: EntreeContours) -> @location(0) vec4<f32> {
    let coord = vec2<i32>(entree.position.xy);
    let base = textureLoad(couleur_image, coord, 0);
    let centre = textureLoad(normales_image, coord, 0);
    let profondeur = textureLoad(profondeur_image, coord, 0);
    let contour =
        est_contour(centre, profondeur, coord, vec2<i32>(1, 0)) ||
        est_contour(centre, profondeur, coord, vec2<i32>(-1, 0)) ||
        est_contour(centre, profondeur, coord, vec2<i32>(0, 1)) ||
        est_contour(centre, profondeur, coord, vec2<i32>(0, -1));
    if contour {
        return vec4<f32>(0.01, 0.015, 0.025, base.a);
    }
    return base;
}
"#;

pub(crate) struct Contours {
    pipeline: wgpu::RenderPipeline,
    groupe: wgpu::BindGroup,
    couleur: wgpu::TextureView,
    normales: wgpu::TextureView,
    profondeur: wgpu::TextureView,
}

impl Contours {
    pub(crate) fn nouveau(
        device: &wgpu::Device,
        format_couleur: wgpu::TextureFormat,
        largeur: u32,
        hauteur: u32,
    ) -> Self {
        let couleur = creer_cible(
            device,
            "couleur hors écran",
            format_couleur,
            largeur,
            hauteur,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let normales = creer_cible(
            device,
            "normales hors écran",
            FORMAT_NORMALES,
            largeur,
            hauteur,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let profondeur = creer_cible(
            device,
            "profondeur hors écran",
            wgpu::TextureFormat::Depth24Plus,
            largeur,
            hauteur,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );

        let disposition = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("disposition contours"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let groupe = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupes contours"),
            layout: &disposition,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&couleur),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&normales),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&profondeur),
                },
            ],
        });

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader contours"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADERS)),
        });
        let disposition_pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline contours"),
            bind_group_layouts: &[&disposition],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pipeline contours"),
            layout: Some(&disposition_pipeline),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_contours"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_contours"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: format_couleur,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            groupe,
            couleur,
            normales,
            profondeur,
        }
    }

    pub(crate) fn vue_couleur(&self) -> &wgpu::TextureView {
        &self.couleur
    }

    pub(crate) fn vue_normales(&self) -> &wgpu::TextureView {
        &self.normales
    }

    pub(crate) fn vue_profondeur(&self) -> &wgpu::TextureView {
        &self.profondeur
    }

    pub(crate) fn dessiner(
        &self,
        encodeur: &mut wgpu::CommandEncoder,
        vue_cible: &wgpu::TextureView,
    ) {
        let mut passe = encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pass contours"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: vue_cible,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        passe.set_pipeline(&self.pipeline);
        passe.set_bind_group(0, &self.groupe, &[]);
        passe.draw(0..3, 0..1);
    }
}

pub(crate) fn fond_normales() -> wgpu::Color {
    wgpu::Color {
        r: 0.5,
        g: 0.5,
        b: 0.5,
        a: 0.0,
    }
}

fn creer_cible(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    largeur: u32,
    hauteur: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: largeur,
                height: hauteur,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

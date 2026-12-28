use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use wgpu::util::DeviceExt;

use super::pipeline::{Dispositions, UniformesModele};
use super::texture::{creer_groupe_texture, ImageRgba};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Sommet {
    pub position: [f32; 3],
    pub normale: [f32; 3],
    pub couleur: [f32; 4],
    pub uv: [f32; 2],
}

impl Sommet {
    pub fn nouveau(
        position: glam::Vec3,
        normale: glam::Vec3,
        couleur: [f32; 4],
        uv: [f32; 2],
    ) -> Self {
        Self {
            position: position.to_array(),
            normale: normale.to_array(),
            couleur,
            uv,
        }
    }

    pub(crate) fn disposition() -> wgpu::VertexBufferLayout<'static> {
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
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 40,
                    shader_location: 3,
                },
            ],
        }
    }
}

pub struct Maillage {
    sommets: wgpu::Buffer,
    indices: wgpu::Buffer,
    format_indices: wgpu::IndexFormat,
    modele: wgpu::Buffer,
    groupe_modele: wgpu::BindGroup,
    groupe_texture: wgpu::BindGroup,
    transparent: bool,
    pub nombre_indices: u32,
}

impl Maillage {
    pub fn nouveau(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
        sommets: &[Sommet],
        indices: &[u16],
        image: Option<&ImageRgba>,
    ) -> Self {
        Self::avec_tampons(
            device,
            queue,
            dispositions,
            sommets,
            bytemuck::cast_slice(indices),
            wgpu::IndexFormat::Uint16,
            image,
        )
    }

    pub fn nouveau_u32(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
        sommets: &[Sommet],
        indices: &[u32],
        image: Option<&ImageRgba>,
    ) -> Self {
        Self::avec_tampons(
            device,
            queue,
            dispositions,
            sommets,
            bytemuck::cast_slice(indices),
            wgpu::IndexFormat::Uint32,
            image,
        )
    }

    fn avec_tampons(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
        sommets: &[Sommet],
        indices_bruts: &[u8],
        format_indices: wgpu::IndexFormat,
        image: Option<&ImageRgba>,
    ) -> Self {
        let modele = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("matrice modèle"),
            contents: bytemuck::bytes_of(&UniformesModele::identite()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let groupe_modele = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("groupe modèle"),
            layout: &dispositions.modele,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: modele.as_entire_binding(),
            }],
        });
        let groupe_texture = creer_groupe_texture(device, queue, &dispositions.texture, image);

        Self {
            sommets: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("sommets"),
                contents: bytemuck::cast_slice(sommets),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("indices"),
                contents: indices_bruts,
                usage: wgpu::BufferUsages::INDEX,
            }),
            format_indices,
            modele,
            groupe_modele,
            groupe_texture,
            transparent: a_transparence(sommets, image),
            nombre_indices: (indices_bruts.len() / taille_index(format_indices)) as u32,
        }
    }

    pub fn est_transparent(&self) -> bool {
        self.transparent
    }

    pub fn definir_modele(&self, queue: &wgpu::Queue, modele: Mat4) {
        queue.write_buffer(
            &self.modele,
            0,
            bytemuck::bytes_of(&modele.to_cols_array_2d()),
        );
    }

    /// Drapeau d'émission dans l'uniforme modèle (offset 64) : un maillage
    /// emissif est rendu à pleine luminosité, ignoré par l'éclairage.
    pub fn definir_emission(&self, queue: &wgpu::Queue, emission: bool) {
        let valeur: f32 = if emission { 1.0 } else { 0.0 };
        queue.write_buffer(&self.modele, 64, bytemuck::bytes_of(&valeur));
    }

    pub fn definir_contour(&self, queue: &wgpu::Queue, contour: bool) {
        let valeur: f32 = if contour { 1.0 } else { 0.0 };
        queue.write_buffer(&self.modele, 68, bytemuck::bytes_of(&valeur));
    }

    pub fn definir_deux_faces(&self, queue: &wgpu::Queue, deux_faces: bool) {
        let valeur: f32 = if deux_faces { 1.0 } else { 0.0 };
        queue.write_buffer(&self.modele, 72, bytemuck::bytes_of(&valeur));
    }

    pub(crate) fn format_indices(&self) -> wgpu::IndexFormat {
        self.format_indices
    }

    pub(crate) fn tampon_sommets(&self) -> &wgpu::Buffer {
        &self.sommets
    }

    pub(crate) fn tampon_indices(&self) -> &wgpu::Buffer {
        &self.indices
    }

    pub(crate) fn groupe_modele(&self) -> &wgpu::BindGroup {
        &self.groupe_modele
    }

    pub(crate) fn groupe_texture(&self) -> &wgpu::BindGroup {
        &self.groupe_texture
    }
}

fn a_transparence(sommets: &[Sommet], image: Option<&ImageRgba>) -> bool {
    sommets.iter().any(|sommet| sommet.couleur[3] < 1.0)
        || image.is_some_and(|image| image.pixels.chunks_exact(4).any(|pixel| pixel[3] < u8::MAX))
}

fn taille_index(format: wgpu::IndexFormat) -> usize {
    match format {
        wgpu::IndexFormat::Uint16 => 2,
        wgpu::IndexFormat::Uint32 => 4,
    }
}

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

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
            ],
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

    pub(crate) fn tampon_sommets(&self) -> &wgpu::Buffer {
        &self.sommets
    }

    pub(crate) fn tampon_indices(&self) -> &wgpu::Buffer {
        &self.indices
    }
}

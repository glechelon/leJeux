use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use glam::Mat4;
use gltf::mesh::Mode;

use super::pipeline::Dispositions;
use super::texture::ImageRgba;
use super::{Maillage, Sommet};

pub fn chemin_asset(nom: &str) -> PathBuf {
    let exe = std::env::current_exe().expect("chemin de l'exécutable");
    for repertoire in exe.ancestors() {
        let candidat = repertoire.join("assets").join(nom);
        if candidat.exists() {
            return candidat;
        }
    }
    PathBuf::from("assets").join(nom)
}

pub struct DonneesSousMaillage {
    pub sommets: Vec<Sommet>,
    pub indices: Vec<u32>,
    pub locale: Mat4,
    pub image: Option<ImageRgba>,
    pub emission: bool,
}

pub struct ModeleGltf {
    sous_maillages: Vec<(Maillage, Mat4)>,
}

impl ModeleGltf {
    pub fn charger(
        chemin: &Path,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
    ) -> anyhow::Result<Self> {
        let sous_maillages = analyser(chemin)?
            .into_iter()
            .map(|donnees| {
                let DonneesSousMaillage {
                    sommets,
                    indices,
                    locale,
                    image,
                    emission,
                } = donnees;
                let maillage = Maillage::nouveau_u32(
                    device,
                    queue,
                    dispositions,
                    &sommets,
                    &indices,
                    image.as_ref(),
                );
                maillage.definir_emission(queue, emission);
                (maillage, locale)
            })
            .collect();
        Ok(Self { sous_maillages })
    }

    pub fn sous_maillages(&self) -> &[(Maillage, Mat4)] {
        &self.sous_maillages
    }
}

pub fn analyser(chemin: &Path) -> anyhow::Result<Vec<DonneesSousMaillage>> {
    let (document, buffers, images) =
        gltf::import(chemin).with_context(|| format!("chargement de {}", chemin.display()))?;

    let mut donnees = Vec::new();
    for scene in document.scenes() {
        for noeud in scene.nodes() {
            explorer_noeud(noeud, Mat4::IDENTITY, &buffers, &images, &mut donnees)?;
        }
    }
    Ok(donnees)
}

fn explorer_noeud(
    noeud: gltf::Node<'_>,
    parent: Mat4,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
    donnees: &mut Vec<DonneesSousMaillage>,
) -> anyhow::Result<()> {
    let locale = parent * Mat4::from_cols_array_2d(&noeud.transform().matrix());
    if let Some(mesh) = noeud.mesh() {
        for primitive in mesh.primitives() {
            donnees.push(lire_primitive(primitive, locale, buffers, images)?);
        }
    }
    for enfant in noeud.children() {
        explorer_noeud(enfant, locale, buffers, images, donnees)?;
    }
    Ok(())
}

fn lire_primitive(
    primitive: gltf::mesh::Primitive<'_>,
    locale: Mat4,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
) -> anyhow::Result<DonneesSousMaillage> {
    if primitive.mode() != Mode::Triangles {
        bail!("primitive non triangulée (mode {:?})", primitive.mode());
    }

    let lecture = primitive.reader(|buffer| buffers.get(buffer.index()).map(|b| &b[..]));
    let positions = lecture.read_positions().context("POSITION manquante")?;
    let normales = lecture.read_normals().context("NORMAL manquante")?;
    let indices = lecture
        .read_indices()
        .context("indices manquants")?
        .into_u32()
        .collect();
    let uvs: Vec<[f32; 2]> = match lecture.read_tex_coords(0) {
        Some(coords) => coords.into_f32().collect(),
        None => Vec::new(),
    };

    let materiau = primitive.material();
    let pbr = materiau.pbr_metallic_roughness();
    let couleur = pbr.base_color_factor();
    let info_texture = pbr.base_color_texture();
    if info_texture.is_some() && uvs.is_empty() {
        bail!("TEXCOORD_0 manquant sur une primitive texturée");
    }
    let image = match info_texture {
        Some(info) => Some(vers_rgba(&images[info.texture().source().index()])?),
        None => None,
    };

    let sommets = positions
        .zip(normales)
        .enumerate()
        .map(|(i, (position, normale))| {
            let uv = uvs.get(i).copied().unwrap_or([0.0; 2]);
            Sommet::nouveau(position.into(), normale.into(), couleur, uv)
        })
        .collect();

    let emission = materiau
        .emissive_factor()
        .into_iter()
        .any(|composante| composante > 0.0);

    Ok(DonneesSousMaillage {
        sommets,
        indices,
        locale,
        image,
        emission,
    })
}

fn vers_rgba(image: &gltf::image::Data) -> anyhow::Result<ImageRgba> {
    let pixels = match image.format {
        gltf::image::Format::R8G8B8A8 => image.pixels.clone(),
        gltf::image::Format::R8G8B8 => image
            .pixels
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        gltf::image::Format::R8 => image
            .pixels
            .iter()
            .flat_map(|&niveaux| [niveaux, niveaux, niveaux, 255])
            .collect(),
        format => bail!("format d'image non supporté: {format:?}"),
    };
    Ok(ImageRgba {
        pixels,
        largeur: image.width,
        hauteur: image.height,
    })
}

#[cfg(test)]
mod tests;

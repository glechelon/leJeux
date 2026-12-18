use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use glam::Mat4;
use gltf::mesh::Mode;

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
}

pub struct ModeleGltf {
    sous_maillages: Vec<(Maillage, Mat4)>,
}

impl ModeleGltf {
    pub fn charger(
        chemin: &Path,
        device: &wgpu::Device,
        disposition_modele: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Self> {
        let sous_maillages = analyser(chemin)?
            .into_iter()
            .map(|donnees| {
                let maillage = Maillage::nouveau_u32(
                    device,
                    disposition_modele,
                    &donnees.sommets,
                    &donnees.indices,
                );
                (maillage, donnees.locale)
            })
            .collect();
        Ok(Self { sous_maillages })
    }

    pub fn sous_maillages(&self) -> &[(Maillage, Mat4)] {
        &self.sous_maillages
    }
}

pub fn analyser(chemin: &Path) -> anyhow::Result<Vec<DonneesSousMaillage>> {
    let (document, buffers, _images) =
        gltf::import(chemin).with_context(|| format!("chargement de {}", chemin.display()))?;

    let mut donnees = Vec::new();
    for scene in document.scenes() {
        for noeud in scene.nodes() {
            explorer_noeud(noeud, Mat4::IDENTITY, &buffers, &mut donnees)?;
        }
    }
    Ok(donnees)
}

fn explorer_noeud(
    noeud: gltf::Node<'_>,
    parent: Mat4,
    buffers: &[gltf::buffer::Data],
    donnees: &mut Vec<DonneesSousMaillage>,
) -> anyhow::Result<()> {
    let locale = parent * Mat4::from_cols_array_2d(&noeud.transform().matrix());
    if let Some(mesh) = noeud.mesh() {
        for primitive in mesh.primitives() {
            donnees.push(lire_primitive(primitive, locale, buffers)?);
        }
    }
    for enfant in noeud.children() {
        explorer_noeud(enfant, locale, buffers, donnees)?;
    }
    Ok(())
}

fn lire_primitive(
    primitive: gltf::mesh::Primitive<'_>,
    locale: Mat4,
    buffers: &[gltf::buffer::Data],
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

    let couleur = primitive
        .material()
        .pbr_metallic_roughness()
        .base_color_factor();
    if primitive
        .material()
        .pbr_metallic_roughness()
        .base_color_texture()
        .is_some()
    {
        log::warn!("texture de couleur ignorée: couleurs plates pour l'instant");
    }

    let sommets = positions
        .zip(normales)
        .map(|(position, normale)| Sommet::nouveau(position.into(), normale.into(), couleur))
        .collect();

    Ok(DonneesSousMaillage {
        sommets,
        indices,
        locale,
    })
}

#[cfg(test)]
mod tests;

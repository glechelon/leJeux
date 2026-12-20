use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use glam::Mat4;
use gltf::mesh::Mode;

use super::pipeline::Dispositions;
use super::texture::ImageRgba;
use super::{Maillage, Sommet};

pub type RotationsLocales = HashMap<String, Mat4>;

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
    noeud: usize,
}

struct NoeudModele {
    nom: String,
    parent: Option<usize>,
    locale: Mat4,
}

struct DonneesModele {
    noeuds: Vec<NoeudModele>,
    sous_maillages: Vec<DonneesSousMaillage>,
}

pub struct ModeleGltf {
    sous_maillages: Vec<(Maillage, Mat4)>,
    noeuds: Vec<NoeudModele>,
    noeud_par_sous_maillage: Vec<usize>,
}

impl ModeleGltf {
    pub fn charger(
        chemin: &Path,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dispositions: &Dispositions,
    ) -> anyhow::Result<Self> {
        let DonneesModele {
            noeuds,
            sous_maillages: donnees_sous_maillages,
        } = analyser_modele(chemin)?;
        let mut noeud_par_sous_maillage = Vec::with_capacity(donnees_sous_maillages.len());
        let sous_maillages = donnees_sous_maillages
            .into_iter()
            .map(|donnees| {
                let DonneesSousMaillage {
                    sommets,
                    indices,
                    locale,
                    image,
                    emission,
                    noeud,
                } = donnees;
                noeud_par_sous_maillage.push(noeud);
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
        Ok(Self {
            sous_maillages,
            noeuds,
            noeud_par_sous_maillage,
        })
    }

    pub fn sous_maillages(&self) -> &[(Maillage, Mat4)] {
        &self.sous_maillages
    }

    pub fn maillages_avec_rotations(&self, rotations: &RotationsLocales) -> Vec<(&Maillage, Mat4)> {
        let mondes = transformations_mondiales(&self.noeuds, rotations);
        self.sous_maillages
            .iter()
            .zip(&self.noeud_par_sous_maillage)
            .map(|((maillage, _), &indice)| (maillage, mondes[indice]))
            .collect()
    }
}

pub fn analyser(chemin: &Path) -> anyhow::Result<Vec<DonneesSousMaillage>> {
    Ok(analyser_modele(chemin)?.sous_maillages)
}

fn analyser_modele(chemin: &Path) -> anyhow::Result<DonneesModele> {
    let (document, buffers, images) =
        gltf::import(chemin).with_context(|| format!("chargement de {}", chemin.display()))?;

    let mut noeuds = Vec::new();
    let mut sous_maillages = Vec::new();
    for scene in document.scenes() {
        for noeud in scene.nodes() {
            explorer_noeud(
                noeud,
                None,
                Mat4::IDENTITY,
                &buffers,
                &images,
                &mut noeuds,
                &mut sous_maillages,
            )?;
        }
    }
    Ok(DonneesModele {
        noeuds,
        sous_maillages,
    })
}

fn explorer_noeud(
    noeud: gltf::Node<'_>,
    parent: Option<usize>,
    parent_monde: Mat4,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
    noeuds: &mut Vec<NoeudModele>,
    donnees: &mut Vec<DonneesSousMaillage>,
) -> anyhow::Result<()> {
    let indice = noeuds.len();
    let locale = Mat4::from_cols_array_2d(&noeud.transform().matrix());
    let monde = parent_monde * locale;
    let nom = noeud
        .name()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("noeud_{indice}"));
    noeuds.push(NoeudModele {
        nom,
        parent,
        locale,
    });

    if let Some(mesh) = noeud.mesh() {
        for primitive in mesh.primitives() {
            donnees.push(lire_primitive(primitive, monde, indice, buffers, images)?);
        }
    }
    for enfant in noeud.children() {
        explorer_noeud(
            enfant,
            Some(indice),
            monde,
            buffers,
            images,
            noeuds,
            donnees,
        )?;
    }
    Ok(())
}

fn transformations_mondiales(noeuds: &[NoeudModele], rotations: &RotationsLocales) -> Vec<Mat4> {
    let mut mondes = vec![None; noeuds.len()];
    for indice in 0..noeuds.len() {
        calculer_monde(noeuds, indice, rotations, &mut mondes);
    }
    mondes.into_iter().map(Option::unwrap).collect()
}

fn calculer_monde(
    noeuds: &[NoeudModele],
    indice: usize,
    rotations: &RotationsLocales,
    mondes: &mut [Option<Mat4>],
) -> Mat4 {
    if let Some(monde) = mondes[indice] {
        return monde;
    }

    let noeud = &noeuds[indice];
    let rotation = rotations.get(&noeud.nom).copied().unwrap_or(Mat4::IDENTITY);
    let locale = noeud.locale * rotation;
    let monde = match noeud.parent {
        Some(parent) => calculer_monde(noeuds, parent, rotations, mondes) * locale,
        None => locale,
    };
    mondes[indice] = Some(monde);
    monde
}

fn lire_primitive(
    primitive: gltf::mesh::Primitive<'_>,
    locale: Mat4,
    noeud: usize,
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
        noeud,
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

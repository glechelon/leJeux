use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use glam::Mat4;
use gltf::mesh::Mode;

use super::{Maillage, Sommet};

pub fn chemin_asset(nom: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(nom)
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
mod tests {
    use super::*;

    fn chemin_cube_test() -> PathBuf {
        chemin_asset("cube_test.gltf")
    }

    #[test]
    fn le_cube_test_est_analyse() {
        let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
        assert_eq!(donnees.len(), 1, "un seul sous-maillage attendu");
        assert_eq!(
            donnees[0].sommets.len(),
            24,
            "24 sommets (normales par face)"
        );
        assert_eq!(
            donnees[0].indices.len(),
            36,
            "36 indices (6 faces triangulées)"
        );
        assert_eq!(
            donnees[0].locale,
            Mat4::IDENTITY,
            "nœud racine sans transform"
        );
        assert_eq!(donnees[0].sommets[0].position, [-0.5, -0.5, 0.5]);
        assert_eq!(donnees[0].sommets[0].normale, [0.0, 0.0, 1.0]);
        let indices_attendus: Vec<u32> = (0..6)
            .flat_map(|face| {
                let base = face * 4;
                [base, base + 1, base + 2, base, base + 2, base + 3]
            })
            .collect();
        assert_eq!(donnees[0].indices, indices_attendus, "indices par face");
    }

    #[test]
    fn la_couleur_de_base_est_cuite_dans_les_sommets() {
        let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
        let attendue = [0.2, 0.5, 0.9, 1.0];
        for sommet in &donnees[0].sommets {
            for (canal, valeur) in sommet.couleur.iter().zip(attendue) {
                assert!(
                    (canal - valeur).abs() < 1e-6,
                    "couleur du sommet {canal} != {valeur}"
                );
            }
        }
    }

    #[test]
    fn les_normales_sont_unitaires() {
        let donnees = analyser(&chemin_cube_test()).expect("analyse du cube de test");
        for sommet in &donnees[0].sommets {
            let normale = glam::Vec3::from(sommet.normale);
            let longueur = normale.length();
            assert!(
                (longueur - 1.0).abs() < 1e-4,
                "normale non unitaire: {normale}"
            );
        }
    }
}

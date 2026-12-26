//! Ambiance lumineuse de la scène : ambiant, astre directionnel et
//! lumières ponctuelles (néons). Le shader multiplie la couleur de base
//! par l'illumination résultante.

use bytemuck::{Pod, Zeroable};

pub const MAX_LUMIERES_PONCTUELLES: usize = 8;

#[derive(Clone, Copy)]
pub struct LumierePonctuelle {
    pub position: [f32; 3],
    pub rayon: f32,
    pub couleur: [f32; 3],
    pub intensite: f32,
}

pub struct Ambiance {
    pub ambiant: [f32; 3],
    pub direction_astre: [f32; 3],
    pub couleur_astre: [f32; 3],
    pub ponctuelles: Vec<LumierePonctuelle>,
    pub jour: bool,
}

impl Ambiance {
    /// Éclairage d'avant M3g (directionnelle blanche, ambiant 0.15) :
    /// valeur par défaut des tampons, utilisée par les tests offscreen.
    pub fn defaut() -> Self {
        Self {
            ambiant: [0.15; 3],
            direction_astre: [0.5, 1.0, 0.3],
            couleur_astre: [1.0; 3],
            ponctuelles: Vec::new(),
            jour: false,
        }
    }

    pub(crate) fn vers_uniformes(&self) -> UniformesLumiere {
        let mut uniformes = UniformesLumiere::zeroed();
        uniformes.ambiant = [self.ambiant[0], self.ambiant[1], self.ambiant[2], 1.0];
        uniformes.direction_astre = [
            self.direction_astre[0],
            self.direction_astre[1],
            self.direction_astre[2],
            0.0,
        ];
        uniformes.couleur_astre = [
            self.couleur_astre[0],
            self.couleur_astre[1],
            self.couleur_astre[2],
            1.0,
        ];
        let nombre = self.ponctuelles.len().min(MAX_LUMIERES_PONCTUELLES);
        uniformes.nombre = nombre as u32;
        for (index, lumiere) in self.ponctuelles.iter().take(nombre).enumerate() {
            uniformes.ponctuelles[index] = LumierePonctuelleUniforme {
                position_rayon: [
                    lumiere.position[0],
                    lumiere.position[1],
                    lumiere.position[2],
                    lumiere.rayon,
                ],
                couleur_intensite: [
                    lumiere.couleur[0],
                    lumiere.couleur[1],
                    lumiere.couleur[2],
                    lumiere.intensite,
                ],
            };
        }
        uniformes
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub(crate) struct UniformesLumiere {
    pub ambiant: [f32; 4],
    pub direction_astre: [f32; 4],
    pub couleur_astre: [f32; 4],
    pub nombre: u32,
    pub _remplissage: [u32; 3],
    pub ponctuelles: [LumierePonctuelleUniforme; MAX_LUMIERES_PONCTUELLES],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub(crate) struct LumierePonctuelleUniforme {
    pub position_rayon: [f32; 4],
    pub couleur_intensite: [f32; 4],
}

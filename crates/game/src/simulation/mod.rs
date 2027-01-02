pub mod evenements;
pub mod gestions;
pub mod interlocuteurs;
pub mod inventaire;
pub mod joueur;
pub mod quete;
pub mod schema;

mod monde;

pub const HAUTEUR_PERSONNAGE: f32 = 1.2;
pub const DEMI_HAUTEUR_PERSONNAGE: f32 = HAUTEUR_PERSONNAGE / 2.0;
pub const RAYON_PERSONNAGE: f32 = 0.3;
pub const ORIENTATION_INITIALE_JOUEUR: f32 = std::f32::consts::PI;

pub use interlocuteurs::{Interlocuteur, PORTEE_INTERACTION};
pub use monde::{CommandeChat, Entrees, Monde, ScanPoursuite, SourceScan, TraceChat, GRAVITE};

#[cfg(test)]
mod tests;

pub mod personnage;
pub mod schema;

mod monde;

pub use monde::{Entrees, Interlocuteur, Monde, GRAVITE, PORTEE_INTERACTION, PORTEE_REBELLE};

#[cfg(test)]
mod tests;

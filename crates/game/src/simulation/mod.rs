pub mod joueur;
pub mod schema;

mod monde;

pub use monde::{Entrees, Interlocuteur, Monde, GRAVITE, PORTEE_INTERACTION};

#[cfg(test)]
mod tests;

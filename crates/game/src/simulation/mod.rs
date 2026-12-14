pub mod personnage;
pub mod schema;

mod monde;

pub use monde::{Entrees, Monde, GRAVITE, PORTEE_REBELLE};

#[cfg(test)]
mod tests;

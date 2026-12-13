//! `engine` — abstractions techniques du moteur.
//!
//! Ce crate ne connaît rien aux règles du jeu : fenêtre, rendu, (plus tard
//! physique, audio, assets). La dépendance est unidirectionnelle :
//! `game` dépend de `engine`, jamais l'inverse.
//!
//! Principe directeur : pas d'abstraction sans besoin concret. Ce crate ne
//! grandit qu'au rythme des jalons du jeu.

pub mod app;
pub mod graphics;

//! Simulation de bataille d'Epic War 5 HD, en Rust (étape 2 de la feuille de route).
//!
//! Portage pas à pas de l'ancienne version TypeScript (supprimée) : même graine et mêmes ordres
//! donnent, pas après pas, la même empreinte d'état qu'elle, ce que vérifient ses batailles de
//! référence (`references/`, `tests/reference.rs`). Utilisée par le jeu (`app/`), sur PC et sur
//! le web.
//!
//! Modules : `setup` (données d'une bataille), `data` (données du jeu, préparation d'une
//! bataille), `battle` (unités, effets, règles du niveau), `random` (hasard à graine, empreinte),
//! `simmath` (sin, cos, atan2).

pub mod battle;
pub mod data;
pub mod random;
pub mod setup;
pub mod simmath;

pub use battle::{Battle, Outcome};
pub use random::{fingerprint, Random};
pub use setup::{Command, Setup};

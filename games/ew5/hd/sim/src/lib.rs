//! Simulation de bataille d'Epic War 5 HD, en Rust (étape 2 de la feuille de route).
//!
//! Portage pas à pas de `src/game/` (TypeScript) : même graine et mêmes ordres doivent donner,
//! pas après pas, la même empreinte d'état que la version TypeScript (`StageBattle.checksum`).
//! Compilée en WebAssembly pour le jeu web, et en natif pour la version PC.
//!
//! Fait : le hasard à graine (`random`) et l'empreinte (`fingerprint`).

pub mod random;
pub mod simmath;

pub use random::{fingerprint, Random};

//! Simulation de bataille d'Epic War 5 HD, en Rust (étape 2 de la feuille de route).
//!
//! Portage pas à pas de `src/game/` (TypeScript) : même graine et mêmes ordres doivent donner,
//! pas après pas, la même empreinte d'état que la version TypeScript (`StageBattle.checksum`).
//! Compilée en WebAssembly pour le jeu web, et en natif pour la version PC.
//!
//! Modules : `setup` (données d'une bataille, JSON de simSetup.ts), `battle` (unités, effets,
//! règles du niveau), `random` (hasard à graine, empreinte), `simmath` (sin, cos, atan2), `wasm`
//! (interface pour le jeu web).

pub mod battle;
pub mod data;
pub mod random;
pub mod setup;
pub mod simmath;
pub mod wasm;

pub use battle::{Battle, Outcome};
pub use random::{fingerprint, Random};
pub use setup::{Command, Setup};

//! Simulation de bataille d'Epic War 5 HD : les règles seules, sans dessin ni son, utilisées par
//! le jeu (`app/`) sur PC et sur le web.
//!
//! Déterministe : la même bataille (réglages, graine, ordres du joueur) se déroule exactement de
//! la même façon sur toute machine (hasard à graine, `simmath` au lieu des fonctions
//! mathématiques de la plateforme). Les batailles de référence (`references/battles.json`,
//! test `battles` du jeu) le vérifient.
//!
//! Modules : `setup` (données d'une bataille), `data` (données du jeu, préparation d'une
//! bataille), `battle` (unités, effets, règles du niveau), `random` (hasard à graine), `simmath`
//! (sin, cos, atan2).

pub mod battle;
pub mod data;
pub mod random;
pub mod setup;
pub mod simmath;

pub use battle::{Battle, Outcome};
pub use random::Random;
pub use setup::{Command, Setup};

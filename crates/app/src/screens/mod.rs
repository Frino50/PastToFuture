//! Écrans du jeu hors bataille (titre, héros, prologues, carte, formation, menus). Chaque écran dit quelles images il lui faut (`Screen::requests`), se
//! dessine avec les briques d'interface à chaque image (`Screen::frame`) et renvoie, s'il y a
//! lieu, l'écran suivant (`Nav`). L'enchaînement est dans `game.rs`.

pub mod camp;
pub mod cover;
pub mod cutscene;
pub mod formation;
pub mod hero;
pub mod map;
pub mod menus;

use ew5_sim::data::GameData;

use crate::assets::Assets;
use crate::audio::Audio;
use crate::bricks::Ui;
use crate::save::Save;
use crate::ui::UiRequest;

/// Ce que les écrans partagent : fichiers du jeu, données, sauvegarde, son.
pub struct GameCtx {
    pub assets: Assets,
    pub data: GameData,
    pub save: Save,
    pub audio: Audio,
}

/// Où aller ensuite.
#[derive(Clone, Debug, PartialEq)]
pub enum Nav {
    Cover,
    HeroSelect,
    /// carte du monde (0) ou une zone (1 à 4)
    Map(u8),
    /// une bataille, puis la carte
    Battle(i64),
    Formation,
    /// le camp (arbre, équipe), ouvert depuis la carte (zone)
    Camp(u8),
    Achievements,
    Options,
    Credits,
    /// prologue ou fin d'un héros, puis l'écran donné
    Cutscene(String, Box<Nav>),
    Quit,
}

/// Un écran.
pub trait Screen {
    /// Images à charger pour cet écran (en plus de celles des briques).
    fn requests(&self, ctx: &GameCtx) -> Vec<UiRequest>;
    /// Dessine l'écran ; renvoie l'écran suivant si le joueur en a demandé un.
    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav>;
    /// Touche enfoncée (noms de KeyboardEvent.code).
    fn key(&mut self, _code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        None
    }
    /// Outil de vérification (captures) : met l'écran dans un état donné (« level:3 »…).
    fn dev(&mut self, _arg: &str, _ctx: &GameCtx) {}
}

/// Texte coupé à la dernière occurrence de `sep` (« Level 1 - The Stirge Pass »).
pub fn split_title(title: &str) -> (String, String) {
    match title.split_once(" - ") {
        Some((kind, name)) => (kind.to_string(), name.to_string()),
        None => (String::new(), title.to_string()),
    }
}

/// Nombre écrit sans décimale s'il est entier.
pub fn js_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

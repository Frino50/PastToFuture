//! La bataille : unités, effets (projectiles, magies, sorts, impacts, sang) et règles du niveau,
//! dans une seule structure `Battle`, répartie en fichiers (`stage`, `units`, `combat`,
//! `behavior`, `effects`).
//!
//! Les unités et les effets sont rangés « par colonnes » : un tableau par propriété (`u.x`,
//! `u.hp`…), parcouru d'un bout à l'autre à chaque pas, ce qui est rapide. Les valeurs sont
//! rangées en `f32` (calcul en `f64`, puis arrondi au rangement).

/// Agrandit d'un coup tous ces tableaux (unités ou effets) à `cap` éléments. Définie avant les
/// sous-modules, qui s'en servent.
macro_rules! grow_all {
    ($s:expr, $cap:expr; $($f:ident),*) => { $( $s.$f.resize($cap, Default::default()); )* };
}

mod behavior;
mod combat;
mod effects;
mod stage;
mod units;

use std::collections::HashMap;

pub use effects::{Def, Effects};
pub use stage::CAVE_MOUTH;
use stage::{Portal, SpawnOpts, Wave};
pub use units::Units;

use crate::random::Random;
use crate::setup::{
    AttackEvent, AttackType, Box4, Buff, Command, Dash, Element, FxKind, HitEffect, HitMark, HitParams, Kind, Setup, Size, Sounds,
    SpellKind, Squad,
};
use crate::simmath::{atan2, cos, sin, DRAG_30, DRAG_98};

pub const FLASH_FPS: f64 = 22.0;
/// Pas de simulation fixe.
pub const DT: f64 = 1.0 / 30.0;
/// Images Flash par pas de simulation.
pub const FF: f64 = FLASH_FPS / 30.0;
/// Groupes du héros, des bâtiments du joueur et des ennemis venus des vagues.
const HERO_GROUP: u8 = 1;
/// Groupes des bases du joueur et de l'ennemi.
const BASE_GROUPS: [u8; 2] = [5, 6];
/// Groupe du héros n° h : le premier garde le groupe d'origine.
fn hero_group(h: usize) -> u8 {
    [HERO_GROUP, 3, 4][h.min(2)]
}
const BUILD_GROUP: u8 = 2;
const WAVE_GROUP: u8 = 90;
const LANE_DEPTH: f64 = 20.0;
const FADE_TIME: f64 = 1.0;
const AI_DELAY: f64 = 12.0 / FLASH_FPS;
const SIGHT: f64 = 100.0;
const BUFF_TIME: f64 = 30.0 * 24.0;
const DOT_TIME: f64 = 20.0 * 24.0;
const STUN_TIME: f64 = 5.0 * 24.0;
const DOT_PERIOD: f64 = 60.0;
const MAX_DECALS: u32 = 400;
const PART_FLOOR: f64 = 230.0;

/// Ce que fait une unité.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum State {
    #[default]
    Move,
    Idle,
    Attack,
    /// touchée (recule, sonnée)
    Hit,
    Dead,
    /// projetée en l'air
    Fly,
}

/// Animation jouée par une unité (rang dans les animations de sa planche).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Anim {
    #[default]
    Standby,
    Move,
    Attack,
    Hit,
    Dead,
    Fly,
    /// se relève après une chute
    Recover,
    /// sonnée
    HitStun,
}

/// Rôle d'une unité dans la bataille.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Role {
    #[default]
    Unit,
    Hero,
    Boss,
    /// bâtiment (tour, mur, portail, château…)
    Structure,
}

/// Comportement d'un effet.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Projectile,
    /// projectile qui retombe et explose
    Bomb,
    /// animation sur place (magie, impact)
    Anim,
    Meteor,
    Tornado,
    Rain,
    /// image seule, sans effet sur la bataille
    Visual,
    /// tache au sol (sang)
    Decal,
    /// débris projeté
    Part,
}

/// a si elle est donnée et non nulle, sinon b (dans les données, 0 veut dire « valeur par
/// défaut »).
fn nonzero_or(a: Option<f64>, b: f64) -> f64 {
    match a {
        Some(v) if v != 0.0 && !v.is_nan() => v,
        _ => b,
    }
}

/// Signe de x (1 ou -1), ou d si x est nul.
fn sign_or(x: f64, d: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        d
    }
}

/// Part des dégâts retirée par une résistance (1 : la moitié, -1 : la moitié en plus, -2 et
/// moins : le double).
fn resist_mult(r: f64) -> f64 {
    if r >= 1.0 {
        0.5
    } else if r == -1.0 {
        -0.5
    } else if r <= -2.0 {
        -1.0
    } else {
        0.0
    }
}

/// Événement émis pendant un pas, pour le jeu : son à jouer, texte au-dessus d'une unité (dégâts,
/// soins, états), unité qui sort d'une grotte. Sans effet sur la simulation.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// nom du son, volume, position x
    Sound(String, f64, f64),
    /// texte, style (0 dégâts, 1 brûlure, 2 soin, 3 poison, 4 gel, 5 foudre), position x, y
    Text(String, f64, f64, f64),
    /// unité qui sort d'une grotte : son numéro
    Emerge(usize),
}

/// Nombre entier (dégâts, soins) écrit sans décimale.
fn whole(v: f64) -> String {
    format!("{}", v as i64)
}

/// Résultat de la bataille.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win,
    Lose,
}

pub struct Battle {
    setup: Setup,
    pub seed: u32,
    pub random: Random,
    pub steps: u64,
    pub time: f64,
    pub mana: f64,
    mana_timer: f64,
    pub result: Option<Outcome>,
    /// unité (vivante ou son corps) de chaque héros
    heroes: Vec<Option<usize>>,
    hero_flag: Vec<f64>,
    /// temps (s) avant le retour d'un héros mort
    hero_timer: Vec<f64>,
    hero_deaths: Vec<u32>,
    /// bases : [joueur, ennemi]
    bases: [Option<usize>; 2],
    slot_flag: Vec<f64>,
    slot_timer: Vec<f64>,
    waves: Vec<Wave>,
    portals: HashMap<usize, Portal>,
    /// boss vivants, dans l'ordre d'apparition
    boss: Vec<usize>,
    /// ordres reçus depuis le début (replay)
    pub commands: Vec<Command>,
    /// sons et textes émis depuis le dernier `take_events`
    pub events: Vec<Event>,

    // --- unités
    kind_index: HashMap<String, usize>,
    max_body: f64,
    capacity: usize,
    high: usize,
    alive_count: u32,
    /// incrémenté à chaque apparition (le rendu ne retrie la profondeur que s'il change)
    spawn_version: u32,
    kills: [u32; 2],
    group_count: Vec<i32>,
    u: Units,
    free: Vec<usize>,
    sorted_idx: [Vec<i32>; 2],
    sorted_x: [Vec<f32>; 2],
    sorted_count: [usize; 2],
    pending: Vec<usize>,
    hit_buf: Vec<usize>,

    // --- effets
    fx_index: HashMap<String, usize>,
    fx_count: usize,
    fx_cap: usize,
    decals: u32,
    fx: Effects,
    fx_buf: Vec<usize>,
}

impl Battle {
    /// Construit la bataille et la met au départ, avec cette graine.
    pub fn new(setup: Setup, seed: u32) -> Self {
        let kind_index = setup.kinds.iter().enumerate().map(|(i, k)| (k.key.clone(), i)).collect();
        let fx_index = setup.fx_kinds.iter().enumerate().map(|(i, k)| (k.name.clone(), i)).collect();
        let mut max_body: f64 = 0.0;
        for k in &setup.kinds {
            max_body = max_body.max(k.body[0].abs()).max(k.body[2].abs());
        }
        let slots = setup.slots.len();
        let mut b = Self {
            setup,
            seed,
            random: Random::new(seed),
            steps: 0,
            time: 0.0,
            mana: 0.0,
            mana_timer: 0.0,
            result: None,
            heroes: Vec::new(),
            hero_flag: Vec::new(),
            hero_timer: Vec::new(),
            hero_deaths: Vec::new(),
            bases: [None, None],
            slot_flag: vec![0.0; slots],
            slot_timer: vec![0.0; slots],
            waves: Vec::new(),
            portals: HashMap::new(),
            boss: Vec::new(),
            commands: Vec::new(),
            events: Vec::new(),
            kind_index,
            max_body,
            capacity: 0,
            high: 0,
            alive_count: 0,
            spawn_version: 0,
            kills: [0, 0],
            group_count: vec![0; 256],
            u: Units::default(),
            free: Vec::new(),
            sorted_idx: [Vec::new(), Vec::new()],
            sorted_x: [Vec::new(), Vec::new()],
            sorted_count: [0, 0],
            pending: Vec::new(),
            hit_buf: Vec::new(),
            fx_index,
            fx_count: 0,
            fx_cap: 0,
            decals: 0,
            fx: Effects::default(),
            fx_buf: Vec::new(),
        };
        b.grow(1024);
        b.fx_grow(256);
        b.reset();
        b
    }

    fn kind_of(&self, i: usize) -> &Kind {
        &self.setup.kinds[self.u.kind[i] as usize]
    }
}

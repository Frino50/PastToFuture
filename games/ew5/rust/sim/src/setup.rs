//! Données d'une bataille, lues du JSON produit par `src/game/simSetup.ts` : types d'unités et
//! leurs animations, effets, tables des projectiles / magies / sorts, et le niveau.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Boîte [x0, y0, x1, y1] dans le repère de l'animation (regard vers la gauche).
pub type Box4 = [f64; 4];

/// Sons (nom, volume) joués ensemble.
pub type Sounds = Vec<(String, f64)>;

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct AnimRange {
    pub start: f64,
    pub length: f64,
}

/// Paramètres d'un coup (`HitParams` de effects.ts).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HitParams {
    pub max_targets: usize,
    pub mult: f64,
    pub effect: String,
    pub impact: f64,
    pub push: f64,
    pub fatality: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HitFx {
    #[serde(rename = "fn")]
    pub name: String,
    pub dx: f64,
    pub dy: f64,
    pub scale: f64,
}

/// Événement d'une attaque, à un instant de l'animation (s depuis son début).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AttackEvent {
    #[serde(rename = "hit")]
    Hit {
        time: f64,
        hit: HitParams,
        #[serde(rename = "box")]
        area: Box4,
        #[serde(skip_serializing_if = "Option::is_none")]
        fx: Option<HitFx>,
        /// sons joués si le coup touche
        #[serde(skip_serializing_if = "Option::is_none")]
        sounds: Option<Sounds>,
    },
    #[serde(rename = "shot", rename_all = "camelCase")]
    Shot {
        time: f64,
        ammo: String,
        dy: f64,
        speed: f64,
        speed_rand: f64,
        aimed: bool,
    },
    #[serde(rename = "magic")]
    Magic { time: f64 },
    #[serde(rename = "sound")]
    Sound { time: f64, name: String, volume: f64 },
}

impl AttackEvent {
    pub fn time(&self) -> f64 {
        match self {
            Self::Hit { time, .. } | Self::Shot { time, .. } | Self::Magic { time } | Self::Sound { time, .. } => *time,
        }
    }
}

/// Type d'unité de la bataille (`Kind` de world.ts, avec ce qui sert de `UnitType`).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Kind {
    pub key: String,
    pub hp: f64,
    pub attack: f64,
    pub attack_type: String,
    pub speed: f64,
    pub cooldown: f64,
    pub resist: HashMap<String, f64>,
    pub elemental: String,
    pub guard: HashMap<String, f64>,
    pub structure: bool,
    pub can_hit: bool,
    pub reduce_damage: f64,
    pub regen: f64,
    pub attack_building: f64,
    pub blood: String,
    /// small, medium ou big (son d'atterrissage)
    pub size: String,
    pub body_parts: Vec<String>,
    /// standby, move, attack, hit, dead, fly, recover, hit_stun
    pub anims: Vec<AnimRange>,
    pub body: Box4,
    pub reach: Box4,
    pub attacks: bool,
    pub ranged: bool,
    pub events: Vec<AttackEvent>,
}

/// Effet (projectile, magie, sort, impact, sang) : durée et zones de frappe de son animation.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FxKind {
    pub name: String,
    pub all: AnimRange,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boom: Option<AnimRange>,
    pub frames: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<Box4>,
    #[serde(rename = "hitBoxes")]
    pub hit_boxes: Vec<Option<Box4>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AmmoDef {
    pub symbol: String,
    pub gravity: f64,
    pub bomb: bool,
    pub elemental: String,
    pub hit: HitParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_frame: Option<f64>,
    /// sons à l'impact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Sounds>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MagicHits {
    pub frames: Vec<f64>,
    pub hit: HitParams,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MagicDef {
    pub symbol: String,
    pub at_caster: bool,
    pub hits: Vec<MagicHits>,
    /// sons au lancement, et quand la magie touche
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast: Option<Sounds>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Sounds>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SpellPart {
    pub dx: f64,
    pub delay: f64,
    pub scale: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SpellDef {
    pub kind: String,
    pub symbol: String,
    pub frames: Vec<f64>,
    pub damage: f64,
    pub elemental: String,
    pub hit: HitParams,
    pub parts: Vec<SpellPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub building: Option<String>,
    /// sons au lancement, et quand le sort touche
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast: Option<Sounds>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Sounds>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StageUnit {
    #[serde(rename = "type")]
    pub role: String,
    pub unit: String,
    pub x: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hp: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StagePortal {
    pub kind: String,
    pub x: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hp: Option<f64>,
    pub spawn: String,
    pub level: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StageWave {
    pub pool: String,
    pub level: f64,
    pub delay: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Stage {
    pub units: Vec<StageUnit>,
    pub portals: Vec<StagePortal>,
    pub waves: Vec<StageWave>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Variant {
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hp: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    pub kind: usize,
    pub group: u8,
    pub pop: f64,
    pub spawn_delay: f64,
}

#[allow(non_snake_case)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Rules {
    pub MAX_BUILDINGS: f64,
    pub BUILD_GROUP: u8,
    pub HERO_GROUP: u8,
    pub START_FLAG: f64,
    pub WAVE_GROUP: u8,
    pub PORTAL_MAX: f64,
    pub WAVE_MAX: f64,
    /// Pendant la recharge de son attaque, une unité ne dépasse plus un ennemi : à distance,
    /// elle reste à portée de tir ; au corps à corps, elle avance jusqu'à le toucher (dans le jeu
    /// d'origine, elle continuait vers son drapeau et pouvait dépasser une tour ou un mur).
    /// Absente des références de la version TypeScript : faux.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub HOLD_IN_REACH: bool,
    /// Une grotte (`portalcave`) fait sortir ses unités par son entrée (`CAVE_MOUTH`), puis
    /// chacune marche jusqu'à un poste devant la grotte (dans le jeu d'origine, elles
    /// apparaissaient n'importe où à 50 unités autour). Elle le signale (`Event::Emerge`).
    /// Absente des références de la version TypeScript : faux.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub CAVE_EXIT: bool,
    /// Une grotte fait sortir ses unités tout au long de la bataille, au même rythme (dans le
    /// jeu d'origine, seulement quand une unité du joueur est à portée, environ 500 unités).
    /// Absente des références de la version TypeScript : faux.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub CAVE_ALWAYS: bool,
}

/// Tout le JSON de `simSetup`.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    pub fps: f64,
    pub length: f64,
    pub mana_max: f64,
    pub rules: Rules,
    pub hero: String,
    pub slots: Vec<Slot>,
    pub kinds: Vec<Kind>,
    pub fx_kinds: Vec<FxKind>,
    pub ammo: HashMap<String, AmmoDef>,
    pub magic: HashMap<String, MagicDef>,
    pub spells: HashMap<String, SpellDef>,
    pub hit_fx: HashMap<String, String>,
    pub blood: HashMap<String, [String; 3]>,
    pub stage: Stage,
    /// réserve → niveau (en texte, comme les clés d'objet JavaScript) → unités
    pub pools: HashMap<String, HashMap<String, Vec<String>>>,
    pub variants: HashMap<String, Variant>,
}

/// Ordre du joueur, appliqué avant le pas n° `step` (`BattleCommand` de stage.ts).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Command {
    #[serde(rename = "flag")]
    Flag { step: u64, slot: i32, x: f64 },
    #[serde(rename = "spell")]
    Spell { step: u64, name: String, x: f64, cost: f64 },
}

impl Command {
    pub fn step(&self) -> u64 {
        match self {
            Self::Flag { step, .. } | Self::Spell { step, .. } => *step,
        }
    }
}

/// Nombre JavaScript écrit comme clé d'objet (1 → "1", 1.5 → "1.5").
pub fn js_key(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

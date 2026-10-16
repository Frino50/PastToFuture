//! Données du jeu et préparation d'une bataille :
//! - `game.json` et les types d'unités (statistiques avec compétences et objet, coups, tirs,
//!   magies, sons de leur attaque) ;
//! - les tables des projectiles, magies, sorts, impacts et du sang ;
//! - les symboles à charger pour un niveau (`required_assets`) ;
//! - les réglages de la bataille pour la simulation (`prepare_battle`), à partir des
//!   animations chargées.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use crate::random::Random;
use crate::setup::{
    AmmoDef, AnimRange, AttackEvent, AttackType, Box4, Dash, Element, FxKind, Guards, HitEffect, HitFx, HitMark, HitParams, Kind, MagicDef,
    MagicHits, Resists, Rules, Setup, Slot, Sounds, Spawner, SpellDef, SpellPart, Stage, StagePortal, StageUnit, StageWave, Variant,
};

mod prepare;
mod tables;
mod units;

pub use prepare::*;
pub use tables::*;
pub use units::*;

pub const FLASH_FPS: f64 = 22.0;

// --- game.json -----------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug)]
pub struct UnitRow {
    pub id: i64,
    pub name_id: String,
    pub name_str: String,
    #[serde(default)]
    pub desc: String,
    pub pop: f64,
    pub health: f64,
    pub unit_size: Option<String>,
    pub blood_color: Option<String>,
    pub enable_hit: bool,
    pub enable_move: bool,
    pub attack: f64,
    pub attack_type: String,
    pub attack_elemental: Option<String>,
    /// absentes pour les bâtiments : pas de résistance inscrite
    pub resist_strike: Option<f64>,
    pub resist_slash: Option<f64>,
    pub resist_pierce: Option<f64>,
    pub resist_magic: Option<f64>,
    pub guard_stun: f64,
    pub guard_fly: f64,
    pub guard_fatality: f64,
    pub guard_burn: f64,
    pub guard_freeze: f64,
    pub guard_shock: f64,
    pub guard_poison: f64,
    pub speed: f64,
    pub wait_action: f64,
    pub wait_spawn: f64,
    #[serde(default)]
    pub abilities: Vec<String>,
}

/// Compétence ou effet d'objet : tous les champs numériques facultatifs.
#[derive(Deserialize, Clone, Debug)]
pub struct AbilityRow {
    pub id: i64,
    pub name_id: String,
    #[serde(default)]
    pub name_str: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub rank: f64,
    pub spell_manacost: Option<f64>,
    #[serde(flatten)]
    pub fields: HashMap<String, Value>,
}

impl AbilityRow {
    /// `Number(a[k]) || 0`
    /// Champ numérique (`Number(a[k]) || 0`).
    pub fn num(&self, k: &str) -> f64 {
        match self.fields.get(k) {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
            Some(Value::Bool(true)) => 1.0,
            Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
    fn text(&self, k: &str) -> Option<&str> {
        self.fields.get(k).and_then(|v| v.as_str()).filter(|s| !s.is_empty())
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct ItemRow {
    pub id: i64,
    pub name_id: String,
    pub name_str: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub ability_name_id: String,
}

/// Sorte d'unité : sa ligne de `units` (`base`, son propre nom par défaut), sa planche, et ce
/// que font ses animations. Les images (`frames`) sont celles de la planche, à partir de 1 ; une
/// image de l'attaque, du repos (qui boucle) ou de la mort joue pendant cette animation.
#[derive(Deserialize, Clone, Debug)]
pub struct KindData {
    pub base: Option<String>,
    pub symbol: String,
    #[serde(default)]
    pub hits: Vec<HitData>,
    #[serde(default)]
    pub shots: Vec<ShotData>,
    /// images où l'unité lance sa magie
    #[serde(default)]
    pub magic: Vec<f64>,
    #[serde(default)]
    pub heals: Vec<HealData>,
    pub spawns: Option<SpawnData>,
    /// marche par à-coups : vitesse pendant ces images de la marche, arrêt ailleurs (sinon, la
    /// vitesse de l'unité)
    #[serde(default)]
    pub walk: Vec<DashData>,
    #[serde(default)]
    pub dashes: Vec<DashData>,
    /// images où l'unité se tue (le bomber, qui explose ensuite dans son animation de mort)
    #[serde(default)]
    pub dies: Vec<f64>,
    #[serde(default)]
    pub sounds: Vec<SoundData>,
}

/// Coup porté aux images `frames` : au plus `targets` ennemis dans la zone de frappe, dégâts
/// × `mult`, puis effet (sauf protection), sonné `stun` s, recul `knock`, chance de coup fatal.
#[derive(Deserialize, Clone, Debug)]
pub struct HitData {
    pub frames: Vec<f64>,
    #[serde(default)]
    pub area: HitArea,
    pub targets: usize,
    pub mult: f64,
    pub effect: HitEffect,
    pub stun: f64,
    pub knock: f64,
    pub fatality: f64,
    /// impact visuel si le coup touche
    pub fx: Option<HitFx>,
    /// sons joués si le coup touche
    #[serde(default)]
    pub sounds: Vec<SoundData>,
}

/// Tir aux images `frames` : projectile `ammo` lancé à `dy` du sol, à la vitesse `speed` plus
/// un tirage jusqu'à `speedRandom` ; `aimed` : vers l'ennemi visé (sinon droit devant).
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShotData {
    pub frames: Vec<f64>,
    pub ammo: String,
    pub dy: f64,
    pub speed: f64,
    pub speed_random: f64,
    #[serde(default)]
    pub aimed: bool,
}

/// Élan : l'unité avance de `speed` px par image, de la première à la dernière image de `frames`.
#[derive(Deserialize, Clone, Debug)]
pub struct DashData {
    pub frames: [f64; 2],
    pub speed: f64,
}

/// Soin aux images `frames` (setHitRegen) : `amount` PV (± 10 %) aux alliés dans la zone de frappe
/// de l'image, bâtiments exceptés.
#[derive(Deserialize, Clone, Debug)]
pub struct HealData {
    pub frames: Vec<f64>,
    pub amount: f64,
}

/// Unités qui sortent d'un bâtiment tout au long de la bataille (spamUnit) : une `unit` toutes
/// les `every` images (tirage entre les deux), tant qu'il y en a moins de `max` en vie.
#[derive(Deserialize, Clone, Debug)]
pub struct SpawnData {
    pub unit: String,
    pub every: [f64; 2],
    pub max: usize,
}

/// Zone d'un coup : celle de frappe de l'image (par défaut), ou le corps de l'unité.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum HitArea {
    #[default]
    Hit,
    Body,
}

/// Son (`frames` : images où il est joué ; vide pour les sons d'un coup qui touche).
#[derive(Deserialize, Clone, Debug)]
pub struct SoundData {
    #[serde(default)]
    pub frames: Vec<f64>,
    pub name: String,
    pub volume: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EnemyVariant {
    pub unit: String,
    pub hp: Option<f64>,
    pub attack: Option<f64>,
    pub scale: Option<f64>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StageData {
    pub id: i64,
    #[serde(default)]
    pub background: String,
    pub background_variant: Option<f64>,
    pub length: f64,
    pub units: Vec<StageUnit>,
    pub portals: Vec<StagePortal>,
    pub waves: Vec<StageWave>,
    pub exp_reward: Option<f64>,
    pub bgm: Option<String>,
    pub unit_reward: Option<String>,
    pub item_reward: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GameData {
    pub units: Vec<UnitRow>,
    pub items: Vec<ItemRow>,
    pub abilities: Vec<AbilityRow>,
    pub kinds: HashMap<String, KindData>,
    pub enemy_variants: HashMap<String, EnemyVariant>,
    /// réserve → niveau → unités
    pub wave_pools: HashMap<String, HashMap<u32, Vec<String>>>,
    pub stages: Vec<StageData>,
    #[serde(default)]
    pub world_map: Value,
}

/// Compétences apprises (identifiants, 0 = non apprise) et objet porté d'une unité du joueur.
#[derive(Clone, Debug, Default)]
pub struct PlayerBonus {
    pub abilities: Vec<i64>,
    pub item: i64,
}

impl GameData {
    /// Ligne de `units` d'une sorte d'unité (son propre nom si elle n'en précise pas).
    pub fn base_of<'a>(&'a self, name: &'a str) -> &'a str {
        self.kinds.get(name).and_then(|k| k.base.as_deref()).unwrap_or(name)
    }
}

/// Lecture de game.json.
pub fn parse_game_data(bytes: &[u8]) -> Result<GameData, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("game.json : {e}"))
}

/// Tableau ordonné pour l'affichage d'une table (tests).
pub fn sorted<V: Clone>(m: &HashMap<String, V>) -> BTreeMap<String, V> {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

//! Données du jeu et préparation d'une bataille :
//! - `game.json` et les types d'unités (statistiques avec compétences et objet, coups, tirs,
//!   magies, sons, lus des scripts d'attaque extraits du jeu Flash) ;
//! - les tables des projectiles, magies, sorts, impacts et du sang ;
//! - les symboles à charger pour un niveau (`required_assets`) ;
//! - les réglages de la bataille pour la simulation (`prepare_battle`), à partir des
//!   animations chargées.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use crate::random::Random;
use crate::setup::{
    AmmoDef, AnimRange, AttackEvent, AttackType, Box4, Element, FxKind, Guards, HitEffect, HitFx, HitParams, Kind, MagicDef, MagicHits,
    Resists, Rules, Setup, Slot, Sounds, SpellDef, SpellPart, Stage, StagePortal, StageUnit, StageWave, Variant,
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

#[derive(Deserialize, Clone, Debug)]
pub struct ScriptAction {
    #[serde(rename = "fn")]
    pub name: String,
    #[serde(default)]
    pub args: Vec<Value>,
    #[serde(default, rename = "onHit")]
    pub on_hit: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ScriptEvent {
    pub frames: Vec<f64>,
    pub actions: Vec<ScriptAction>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct UnitScript {
    #[serde(default)]
    pub events: Vec<ScriptEvent>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct UnitSymbol {
    pub symbol: String,
    pub base: String,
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
    pub unit_symbols: HashMap<String, UnitSymbol>,
    pub unit_scripts: HashMap<String, UnitScript>,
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

/// Lecture de game.json.
pub fn parse_game_data(bytes: &[u8]) -> Result<GameData, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("game.json : {e}"))
}

/// Tableau ordonné pour l'affichage d'une table (tests).
pub fn sorted<V: Clone>(m: &HashMap<String, V>) -> BTreeMap<String, V> {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

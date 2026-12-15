//! Données du jeu et préparation d'une bataille :
//! - `game.json` : règles, unités, coups et tirs de chaque sorte d'unité, projectiles, magies,
//!   sorts, sang, niveaux ; et les types d'unités (statistiques avec compétences et objet) ;
//! - les symboles à charger pour un niveau (`required_assets`) ;
//! - les réglages de la bataille pour la simulation (`prepare_battle`), à partir des
//!   animations chargées.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use crate::setup::{
    AmmoDef, AnimRange, AttackEvent, AttackType, Box4, Dash, Element, FxKind, Guards, HitFx, HitMark, HitParams, Kind, MagicDef, Resists,
    Rules, Setup, Size, Slot, Sounds, Spawner, SpellDef, Stage, StageBase, StagePortal, StageUnit, StageWave, Table, Variant,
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
    #[serde(default)]
    pub unit_size: Size,
    pub blood_color: Option<String>,
    pub enable_hit: bool,
    pub enable_move: bool,
    pub attack: f64,
    pub attack_type: AttackType,
    #[serde(default)]
    pub attack_elemental: Element,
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
    /// équipe : un seul emplacement de la formation fait sortir ces unités, une de chaque (les
    /// Power Goblins) ; leurs statistiques sont les leurs, avec les compétences et l'objet de
    /// l'équipe
    #[serde(default)]
    pub team: Vec<String>,
}

/// Compétence ou effet d'objet, et ce qu'il ajoute aux statistiques.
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
    pub bonus: StatBonus,
}

/// Ce qu'une compétence ou un objet ajoute (0 : rien) : PV et attaque (en points, puis en part),
/// part des dégâts évités, résistances (qui remplacent celles de l'unité), élément, vitesse,
/// PV rendus, dégâts aux bâtiments, population.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct StatBonus {
    pub health: f64,
    pub health_boost: f64,
    pub attack: f64,
    pub damage_mult: f64,
    pub defense_mult: f64,
    pub resist_strike: f64,
    pub resist_slash: f64,
    pub resist_pierce: f64,
    pub resist_magic: f64,
    pub attack_elemental: Option<Element>,
    pub speed: f64,
    pub health_regen: f64,
    pub attack_building: f64,
    pub pop: f64,
}

impl StatBonus {
    pub fn resist(&self, t: AttackType) -> f64 {
        match t {
            AttackType::None => 0.0,
            AttackType::Strike => self.resist_strike,
            AttackType::Slash => self.resist_slash,
            AttackType::Pierce => self.resist_pierce,
            AttackType::Magic => self.resist_magic,
        }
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
    /// grotte : ses unités sortent par son entrée, tout au long de la bataille
    #[serde(default)]
    pub cave: bool,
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

/// Coup porté aux images `frames` (voir `HitParams`), dans la zone `area`.
#[derive(Deserialize, Clone, Debug)]
pub struct HitData {
    pub frames: Vec<f64>,
    #[serde(default)]
    pub area: HitArea,
    #[serde(flatten)]
    pub hit: HitParams,
    /// impact visuel si le coup touche
    pub fx: Option<HitFx>,
    /// sons joués si le coup touche
    #[serde(default)]
    pub sounds: Sounds,
}

/// Tir aux images `frames` : projectile `ammo` lancé à `dy` du sol (et `dx` devant l'unité), à
/// la vitesse `speed` plus un tirage jusqu'à `speedRandom` ; `aimed` : vers l'ennemi visé (sinon
/// droit devant) ; `lift` : tir en cloche, vitesse verticale de départ (px par image, < 0 vers le
/// haut), la vitesse `speed` étant alors toute horizontale (canon de Popo).
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShotData {
    pub frames: Vec<f64>,
    pub ammo: String,
    pub dy: f64,
    #[serde(default)]
    pub dx: f64,
    pub speed: f64,
    pub speed_random: f64,
    #[serde(default)]
    pub aimed: bool,
    pub lift: Option<f64>,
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
    /// bases du niveau (voir `Stage`) ; absentes : l'ancien format
    #[serde(default)]
    pub player_base: Option<StageBase>,
    #[serde(default)]
    pub enemy_base: Option<StageBase>,
    /// or gagné en détruisant la base ennemie
    #[serde(default)]
    pub gold_reward: f64,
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
    pub rules: Rules,
    pub kinds: HashMap<String, KindData>,
    pub ammo: Table<AmmoDef>,
    pub magic: Table<MagicDef>,
    pub spells: Table<SpellDef>,
    /// giclée, grande giclée, flaque, par couleur
    pub blood: Table<[String; 3]>,
    /// morceaux du corps quand une unité éclate : `<préfixe>_part0..2`
    pub body_parts: HashMap<String, String>,
    pub enemy_variants: HashMap<String, EnemyVariant>,
    /// réserve → niveau → unités
    pub wave_pools: HashMap<String, HashMap<u32, Vec<String>>>,
    pub stages: Vec<StageData>,
    #[serde(default)]
    pub world_map: Value,
    /// arbre de déblocage (héros, unités, sorts, objets)
    #[serde(default)]
    pub tree: Vec<TreeNode>,
}

/// Un nœud de l'arbre : un niveau par coût ; `req` : nœuds à avoir (`id` : niveau 1, `id:3` : niveau 3).
#[derive(Deserialize, Clone, Debug)]
pub struct TreeNode {
    pub id: String,
    /// hero, unit, spell ou item
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub req: Vec<String>,
    pub costs: Vec<i64>,
    /// acquis dès le début
    #[serde(default)]
    pub start: bool,
    /// place dans le dessin de l'arbre (centre en 0, 0)
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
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

    /// Morceaux du corps d'une unité qui éclate (aucun si elle n'en a pas).
    pub fn body_parts_of(&self, name_id: &str) -> Vec<String> {
        self.body_parts
            .get(name_id)
            .map(|p| (0..3).map(|k| format!("{p}_part{k}")).collect())
            .unwrap_or_default()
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

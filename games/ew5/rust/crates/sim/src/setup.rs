//! Données d'une bataille, préparées par `data::prepare_battle` : types d'unités et leurs
//! animations, effets, tables des projectiles / magies / sorts, et le niveau.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Boîte [x0, y0, x1, y1] dans le repère de l'animation (regard vers la gauche).
pub type Box4 = [f64; 4];

/// Sons (nom, volume) joués ensemble.
pub type Sounds = Vec<(String, f64)>;

/// Type d'une attaque, et de la résistance qui s'y oppose.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum AttackType {
    /// aucun (bâtiments)
    #[default]
    None,
    Strike,
    Slash,
    Pierce,
    Magic,
}

impl AttackType {
    pub const ALL: [Self; 4] = [Self::Strike, Self::Slash, Self::Pierce, Self::Magic];

    /// Nom dans les données (`strike`…) ; autre chose : aucun.
    pub fn parse(s: &str) -> Self {
        match s {
            "strike" => Self::Strike,
            "slash" => Self::Slash,
            "pierce" => Self::Pierce,
            "magic" => Self::Magic,
            _ => Self::None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Strike => "strike",
            Self::Slash => "slash",
            Self::Pierce => "pierce",
            Self::Magic => "magic",
        }
    }
}

/// Élément d'une attaque : l'état qu'il peut donner (brûlure, gel…).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Element {
    #[default]
    None,
    Fire,
    Ice,
    Thunder,
    Poison,
    Dark,
}

impl Element {
    /// Nom dans les données (`fire`…) ; autre chose : aucun.
    pub fn parse(s: &str) -> Self {
        match s {
            "fire" => Self::Fire,
            "ice" => Self::Ice,
            "thunder" => Self::Thunder,
            "poison" => Self::Poison,
            "dark" => Self::Dark,
            _ => Self::None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Fire => "fire",
            Self::Ice => "ice",
            Self::Thunder => "thunder",
            Self::Poison => "poison",
            Self::Dark => "dark",
        }
    }
}

/// Ce qu'un coup fait à sa cible si elle n'y résiste pas.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HitEffect {
    #[default]
    None,
    /// recule, sonnée
    Stun,
    /// projetée en l'air
    Fly,
}

impl HitEffect {
    pub fn parse(s: &str) -> Self {
        match s {
            "stun" => Self::Stun,
            "fly" => Self::Fly,
            _ => Self::None,
        }
    }
}

/// Résistance à chaque type d'attaque (1 : moitié des dégâts, -1 : moitié en plus…) ; absente
/// quand rien n'est inscrit (bâtiments), ce que l'écran de formation distingue de 0.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Resists {
    pub strike: Option<f64>,
    pub slash: Option<f64>,
    pub pierce: Option<f64>,
    pub magic: Option<f64>,
}

impl Resists {
    /// Résistance inscrite à ce type d'attaque.
    pub fn of(&self, t: AttackType) -> Option<f64> {
        match t {
            AttackType::None => None,
            AttackType::Strike => self.strike,
            AttackType::Slash => self.slash,
            AttackType::Pierce => self.pierce,
            AttackType::Magic => self.magic,
        }
    }

    pub fn set(&mut self, t: AttackType, v: Option<f64>) {
        match t {
            AttackType::None => {}
            AttackType::Strike => self.strike = v,
            AttackType::Slash => self.slash = v,
            AttackType::Pierce => self.pierce = v,
            AttackType::Magic => self.magic = v,
        }
    }

    /// Résistance à ce type d'attaque, 0 si rien n'est inscrit.
    pub fn get(&self, t: AttackType) -> f64 {
        self.of(t).unwrap_or(0.0)
    }
}

/// Protection contre chaque effet ou état (chance de l'éviter, de 0 à 1).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Guards {
    pub stun: f64,
    pub fly: f64,
    pub fatality: f64,
    pub burn: f64,
    pub freeze: f64,
    pub shock: f64,
    pub poison: f64,
}

impl Guards {
    /// Protection contre l'effet d'un coup.
    pub fn against_effect(&self, e: HitEffect) -> f64 {
        match e {
            HitEffect::None => 0.0,
            HitEffect::Stun => self.stun,
            HitEffect::Fly => self.fly,
        }
    }

    /// Protection contre l'état que donne un élément (feu : brûlure, glace : gel…).
    pub fn against_element(&self, e: Element) -> f64 {
        match e {
            Element::None | Element::Dark => 0.0,
            Element::Fire => self.burn,
            Element::Ice => self.freeze,
            Element::Thunder => self.shock,
            Element::Poison => self.poison,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AnimRange {
    pub start: f64,
    pub length: f64,
}

/// Paramètres d'un coup.
#[derive(Clone, Debug)]
pub struct HitParams {
    pub max_targets: usize,
    pub mult: f64,
    pub effect: HitEffect,
    pub impact: f64,
    pub push: f64,
    pub fatality: f64,
}

/// Impact visuel d'un coup : une planche `hit_*_mc`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HitMark {
    Slash,
    Pierce,
    Strike,
    Crush,
    Fatal,
    Magic,
    Impact,
}

impl HitMark {
    pub const ALL: [Self; 7] = [
        Self::Slash,
        Self::Pierce,
        Self::Strike,
        Self::Crush,
        Self::Fatal,
        Self::Magic,
        Self::Impact,
    ];

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Slash => "hit_slash_mc",
            Self::Pierce => "hit_pierce_mc",
            Self::Strike => "hit_strike_mc",
            Self::Crush => "hit_crush_mc",
            Self::Fatal => "hit_fatal_mc",
            Self::Magic => "hit_magic_mc",
            Self::Impact => "hit_impact_mc",
        }
    }
}

/// Impact visuel d'un coup qui touche, décalé (`dx` < 0 : devant l'unité) et à l'échelle.
#[derive(Clone, Debug, Deserialize)]
pub struct HitFx {
    pub kind: HitMark,
    pub dx: f64,
    pub dy: f64,
    pub scale: f64,
}

/// Événement d'une attaque, à un instant de l'animation (s depuis son début).
#[derive(Clone, Debug)]
pub enum AttackEvent {
    Hit {
        time: f64,
        hit: HitParams,
        area: Box4,
        fx: Option<HitFx>,
        /// sons joués si le coup touche
        sounds: Sounds,
    },
    Shot {
        time: f64,
        ammo: String,
        dy: f64,
        speed: f64,
        speed_rand: f64,
        aimed: bool,
    },
    Magic {
        time: f64,
    },
    Sound {
        time: f64,
        name: String,
        volume: f64,
    },
    /// l'unité se tue (setDead)
    Die {
        time: f64,
    },
    /// soin des alliés dans la zone (setHitRegen)
    Heal {
        time: f64,
        amount: f64,
        area: Box4,
    },
}

impl AttackEvent {
    pub fn time(&self) -> f64 {
        match self {
            Self::Hit { time, .. }
            | Self::Shot { time, .. }
            | Self::Magic { time }
            | Self::Sound { time, .. }
            | Self::Die { time }
            | Self::Heal { time, .. } => *time,
        }
    }
}

/// Sorte d'unité de la bataille.
#[derive(Clone, Debug)]
pub struct Kind {
    pub key: String,
    pub hp: f64,
    pub attack: f64,
    pub attack_type: AttackType,
    pub speed: f64,
    pub cooldown: f64,
    pub resist: Resists,
    pub elemental: Element,
    pub guard: Guards,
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
    /// événements de l'attaque, du repos (qui boucle) et de la mort, triés par instant
    pub events: Vec<AttackEvent>,
    pub idle_events: Vec<AttackEvent>,
    pub death_events: Vec<AttackEvent>,
    /// unités qui sortent de ce bâtiment
    pub spawns: Option<Spawner>,
    /// marche par à-coups (vide : à la vitesse de l'unité)
    pub walk: Vec<Dash>,
    pub dashes: Vec<Dash>,
}

/// Unités qui sortent d'un bâtiment : une `unit` toutes les `every` s (tirage entre les deux),
/// tant qu'il y en a moins de `max` en vie.
#[derive(Clone, Debug)]
pub struct Spawner {
    pub unit: String,
    pub every: [f64; 2],
    pub max: usize,
}

/// Élan ou pas de marche : pendant l'animation `anim` (rang dans `Kind::anims`), de `from` à `to`
/// (s depuis son début), l'unité avance de `speed` px par image Flash.
#[derive(Clone, Copy, Debug)]
pub struct Dash {
    pub anim: usize,
    pub from: f64,
    pub to: f64,
    pub speed: f64,
}

/// Effet (projectile, magie, sort, impact, sang) : durée et zones de frappe de son animation.
#[derive(Clone, Debug)]
pub struct FxKind {
    pub name: String,
    pub all: AnimRange,
    pub boom: Option<AnimRange>,
    pub frames: usize,
    pub reach: Option<Box4>,
    pub hit_boxes: Vec<Option<Box4>>,
}

#[derive(Clone, Debug)]
pub struct AmmoDef {
    pub symbol: String,
    pub gravity: f64,
    pub bomb: bool,
    pub elemental: Element,
    pub hit: HitParams,
    pub hit_frame: Option<f64>,
    /// sons à l'impact
    pub sound: Option<Sounds>,
}

#[derive(Clone, Debug)]
pub struct MagicHits {
    pub frames: Vec<f64>,
    pub hit: HitParams,
}

#[derive(Clone, Debug)]
pub struct MagicDef {
    pub symbol: String,
    pub at_caster: bool,
    pub hits: Vec<MagicHits>,
    /// sons au lancement, et quand la magie touche
    pub cast: Option<Sounds>,
    pub sound: Option<Sounds>,
}

#[derive(Clone, Debug)]
pub struct SpellPart {
    pub dx: f64,
    pub delay: f64,
    pub scale: f64,
}

#[derive(Clone, Debug)]
pub struct SpellDef {
    pub kind: String,
    pub symbol: String,
    pub frames: Vec<f64>,
    pub damage: f64,
    pub elemental: Element,
    pub hit: HitParams,
    pub parts: Vec<SpellPart>,
    pub building: Option<String>,
    /// sons au lancement, et quand le sort touche
    pub cast: Option<Sounds>,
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
    pub level: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StageWave {
    pub pool: String,
    pub level: u32,
    pub delay: f64,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub units: Vec<StageUnit>,
    pub portals: Vec<StagePortal>,
    pub waves: Vec<StageWave>,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub unit: String,
    pub hp: Option<f64>,
    pub attack: Option<f64>,
    pub scale: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub kind: usize,
    pub group: u8,
    pub pop: f64,
    pub spawn_delay: f64,
}

#[allow(non_snake_case)]
#[derive(Clone, Debug)]
pub struct Rules {
    pub MAX_BUILDINGS: f64,
    pub BUILD_GROUP: u8,
    pub HERO_GROUP: u8,
    pub START_FLAG: f64,
    pub WAVE_GROUP: u8,
    pub PORTAL_MAX: f64,
    pub WAVE_MAX: f64,
}

/// Tout ce qu'il faut pour une bataille.
#[derive(Clone, Debug)]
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
    pub blood: HashMap<String, [String; 3]>,
    pub stage: Stage,
    /// réserve → niveau → unités
    pub pools: HashMap<String, HashMap<u32, Vec<String>>>,
    pub variants: HashMap<String, Variant>,
}

/// Ordre du joueur, appliqué avant le pas n° `step`.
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

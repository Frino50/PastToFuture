//! Données d'une bataille, préparées par `data::prepare_battle` : types d'unités et leurs
//! animations, effets, tables des projectiles / magies / sorts, et le niveau.

use std::collections::{BTreeMap, HashMap};
use std::ops::Index;

use serde::{Deserialize, Deserializer, Serialize};

/// Boîte [x0, y0, x1, y1] dans le repère de l'animation (regard vers la gauche).
pub type Box4 = [f64; 4];

/// Son joué, à ce volume (0 à 1).
#[derive(Clone, Debug, Deserialize)]
pub struct Sound {
    pub name: String,
    pub volume: f64,
}

/// Sons joués ensemble.
pub type Sounds = Vec<Sound>;

/// Type d'une attaque, et de la résistance qui s'y oppose.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Deserialize)]
#[serde(from = "String")]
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
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Deserialize)]
#[serde(from = "String")]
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

/// Paramètres d'un coup : au plus `max_targets` cibles, dégâts × `mult`, puis `effect` avec la
/// chance `chance` (moins la protection de la cible), recul `knock`, chance de coup fatal.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct HitParams {
    #[serde(rename = "targets")]
    pub max_targets: usize,
    pub mult: f64,
    #[serde(default)]
    pub effect: HitEffect,
    #[serde(default)]
    pub chance: f64,
    #[serde(default)]
    pub knock: f64,
    #[serde(default)]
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
        /// rang dans `Setup::ammo`
        ammo: usize,
        dx: f64,
        dy: f64,
        speed: f64,
        speed_rand: f64,
        aimed: bool,
        /// tir en cloche : vitesse verticale de départ (voir `ShotData::lift`)
        lift: Option<f64>,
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
    /// rang de sa couleur dans `Setup::blood` (aucun : ne saigne pas)
    pub blood: Option<usize>,
    pub size: Size,
    /// sa magie (castMagic), rang dans `Setup::magic`
    pub magic: Option<usize>,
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
    /// grotte (portail) : ses unités sortent par son entrée
    pub cave: bool,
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

/// Table nommée : définitions rangées par nom, désignées par leur rang une fois la bataille
/// préparée.
#[derive(Clone, Debug)]
pub struct Table<T> {
    names: Vec<String>,
    defs: Vec<T>,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self {
            names: Vec::new(),
            defs: Vec::new(),
        }
    }
}

impl<T> Table<T> {
    pub fn index(&self, name: &str) -> Option<usize> {
        self.names.binary_search_by(|n| n.as_str().cmp(name)).ok()
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.index(name).map(|i| &self.defs[i])
    }

    pub fn name(&self, i: usize) -> &str {
        &self.names[i]
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.names.iter().map(String::as_str).zip(&self.defs)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.defs.iter()
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }
}

impl<T> Index<usize> for Table<T> {
    type Output = T;

    fn index(&self, i: usize) -> &T {
        &self.defs[i]
    }
}

impl<T> FromIterator<(String, T)> for Table<T> {
    fn from_iter<I: IntoIterator<Item = (String, T)>>(iter: I) -> Self {
        let (names, defs) = iter.into_iter().collect::<BTreeMap<_, _>>().into_iter().unzip();
        Self { names, defs }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Table<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(BTreeMap::<String, T>::deserialize(d)?.into_iter().collect())
    }
}

/// Projectile (Ammo/*.as).
#[derive(Clone, Debug, Deserialize)]
pub struct AmmoDef {
    pub symbol: String,
    pub gravity: f64,
    /// bombe : explose au sol, et frappe à cette image de son explosion
    pub bomb: Option<f64>,
    #[serde(default)]
    pub element: Element,
    pub hit: HitParams,
    /// perçage : le projectile continue après une touche, jusqu'à `hits` touches, une toutes les
    /// `every` images Flash au plus (lance, pierre) ; sinon il disparaît à la première
    pub pierce: Option<Pierce>,
    /// impact dessiné quand une flèche touche
    #[serde(default = "pierce")]
    pub mark: HitMark,
    /// sons à l'impact
    #[serde(default)]
    pub sounds: Sounds,
    /// bombe qui éclate en projectiles (voir `Burst`) au lieu de frapper autour d'elle
    pub burst: Option<Burst>,
    /// projectile qui se plante au sol et y reste ce nombre d'images (aiguilles), au lieu de
    /// disparaître en le touchant
    pub stick: Option<f64>,
    /// projectile qui disparaît en montant au-dessus de cette hauteur (sortie de l'écran
    /// d'origine)
    pub ceiling: Option<f64>,
}

/// Éclatement d'une bombe (boule à pointes de Popo, SpikeBall.as) : elle explose au sol, ou en
/// l'air après `fuse` images de vol ; à l'image `bomb` de son explosion, elle lance `count`
/// projectiles `ammo` en étoile, le premier à `step` degrés puis tous les `step` degrés, à
/// `speed` px par image plus un tirage jusqu'à `speedRandom`.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Burst {
    pub ammo: String,
    pub count: u8,
    pub step: f64,
    pub speed: f64,
    pub speed_random: f64,
    pub fuse: f64,
}

/// Perçage d'un projectile (voir `AmmoDef::pierce`).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Pierce {
    pub hits: u8,
    pub every: f64,
}

fn pierce() -> HitMark {
    HitMark::Pierce
}

/// Coups d'une magie aux images `frames`.
#[derive(Clone, Debug, Deserialize)]
pub struct MagicHits {
    pub frames: Vec<f64>,
    #[serde(flatten)]
    pub hit: HitParams,
}

/// Magie d'unité (castMagic → Ammo/Magic*.as) : sur la cible, ou sur l'unité (`atCaster`).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MagicDef {
    pub symbol: String,
    #[serde(default)]
    pub at_caster: bool,
    pub hits: Vec<MagicHits>,
    /// sons au lancement, et quand la magie touche
    #[serde(default)]
    pub cast: Sounds,
    #[serde(default)]
    pub sounds: Sounds,
}

/// Ce que fait un sort.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpellKind {
    /// soigne le héros
    Firstaid,
    /// soigne les alliés touchés de `power` PV
    Heal,
    Rage,
    Regen,
    Shield,
    /// pluie de flèches
    Arrows,
    Damage,
    Tornado,
    Meteor,
    /// construit `building`
    Build,
}

impl SpellKind {
    /// Bonus donné aux alliés touchés.
    pub fn buff(self) -> Option<Buff> {
        match self {
            Self::Rage => Some(Buff::Rage),
            Self::Regen => Some(Buff::Regen),
            Self::Shield => Some(Buff::Shield),
            _ => None,
        }
    }

    /// Sort qui touche les alliés (soins, bonus) et non les ennemis.
    pub fn on_allies(self) -> bool {
        self == Self::Heal || self.buff().is_some()
    }
}

/// Bonus d'un sort : rage (attaque × 1,5), bouclier (dégâts ÷ 2), régénération.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Buff {
    Rage,
    Shield,
    Regen,
}

/// Une animation d'un sort, décalée de `dx`, retardée de `delay` images Flash, à l'échelle.
#[derive(Clone, Debug, Deserialize)]
pub struct SpellPart {
    #[serde(default)]
    pub dx: f64,
    #[serde(default)]
    pub delay: f64,
    #[serde(default = "one")]
    pub scale: f64,
}

fn one() -> f64 {
    1.0
}

fn one_part() -> Vec<SpellPart> {
    vec![SpellPart {
        dx: 0.0,
        delay: 0.0,
        scale: 1.0,
    }]
}

/// Sort du joueur (SpellMgr.summonSpell → Spell/*.as) : son animation frappe aux images `frames`.
#[derive(Clone, Debug, Deserialize)]
pub struct SpellDef {
    pub kind: SpellKind,
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub frames: Vec<f64>,
    /// dégâts, ou PV rendus par les soins
    #[serde(default)]
    pub power: f64,
    #[serde(default)]
    pub element: Element,
    #[serde(default)]
    pub hit: HitParams,
    #[serde(default = "one_part")]
    pub parts: Vec<SpellPart>,
    pub building: Option<String>,
    /// sons au lancement, et quand le sort touche
    #[serde(default)]
    pub cast: Sounds,
    #[serde(default)]
    pub sounds: Sounds,
}

/// Taille d'une unité (son quand elle retombe).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Deserialize)]
#[serde(from = "String")]
pub enum Size {
    Small,
    #[default]
    Medium,
    Big,
}

impl From<String> for Size {
    fn from(s: String) -> Self {
        Self::parse(&s)
    }
}

impl From<String> for AttackType {
    fn from(s: String) -> Self {
        Self::parse(&s)
    }
}

impl From<String> for Element {
    fn from(s: String) -> Self {
        Self::parse(&s)
    }
}

impl Size {
    pub fn parse(s: &str) -> Self {
        match s {
            "small" => Self::Small,
            "big" => Self::Big,
            _ => Self::Medium,
        }
    }
}

/// Qui reçoit un ordre de drapeau : le héros, ou un groupe de la formation (écrit -1 ou son rang
/// dans les ordres enregistrés).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(from = "i32", into = "i32")]
pub enum Squad {
    /// le héros n° h (le premier : 0)
    Hero(usize),
    Slot(usize),
}

impl From<i32> for Squad {
    fn from(v: i32) -> Self {
        usize::try_from(v).map_or_else(|_| Self::Hero((-i64::from(v) - 1) as usize), Self::Slot)
    }
}

impl From<Squad> for i32 {
    fn from(s: Squad) -> Self {
        match s {
            Squad::Hero(h) => -1 - h as i32,
            Squad::Slot(n) => n as i32,
        }
    }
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

/// Une base : une structure du niveau (château du joueur ou de l'ennemi) dont la destruction
/// décide de la bataille.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StageBase {
    pub kind: String,
    pub x: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub units: Vec<StageUnit>,
    pub portals: Vec<StagePortal>,
    pub waves: Vec<StageWave>,
    /// bases : avec elles, on gagne en détruisant la base ennemie et on perd avec la sienne
    /// (sans elles : l'ancien niveau, boss à tuer et héros à garder en vie)
    pub player_base: Option<StageBase>,
    pub enemy_base: Option<StageBase>,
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
    /// sortes que l'emplacement fait sortir : une seule, ou une équipe (une de chaque, la moins
    /// présente d'abord)
    pub kinds: Vec<usize>,
    pub group: u8,
    pub pop: f64,
    pub spawn_delay: f64,
}

/// Règles de la bataille (`rules` de game.json).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    pub mana_max: f64,
    /// position de départ des drapeaux
    pub start_flag: f64,
    /// bâtiments du joueur en même temps
    pub max_buildings: usize,
    /// unités en vie par portail, et sorties des vagues
    pub portal_max: usize,
    pub wave_max: usize,
    /// retour d'un héros mort, en images Flash (0 : 200), × `hero_respawn_growth` à chaque mort (0 : 1,5)
    #[serde(default)]
    pub hero_respawn: f64,
    #[serde(default)]
    pub hero_respawn_growth: f64,
    /// rythme de la bataille : 1 = vitesses d'origine, moins = plus lent (0 : 1)
    #[serde(default)]
    pub pace: f64,
}

/// Tout ce qu'il faut pour une bataille.
#[derive(Clone, Debug)]
pub struct Setup {
    pub fps: f64,
    pub length: f64,
    pub rules: Rules,
    /// sortes des héros (3 au plus) ; l'emplacement n° s appartient au héros s / 2
    pub heroes: Vec<String>,
    pub slots: Vec<Slot>,
    pub kinds: Vec<Kind>,
    pub fx_kinds: Vec<FxKind>,
    pub ammo: Table<AmmoDef>,
    pub magic: Table<MagicDef>,
    pub spells: Table<SpellDef>,
    /// giclée, grande giclée, flaque, par couleur
    pub blood: Table<[String; 3]>,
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
    Flag { step: u64, slot: Squad, x: f64 },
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

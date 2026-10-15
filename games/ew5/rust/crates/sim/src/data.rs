//! Données du jeu et préparation d'une bataille, portées du TypeScript :
//! - `game.json` et les types d'unités (`src/game/gameData.ts` : totalStats, unitTypeFrom) ;
//! - les tables des projectiles, magies, sorts, impacts et du sang (`src/game/effects.ts`) ;
//! - les symboles à charger pour un niveau (`requiredAssets`, `src/game/stage.ts`) ;
//! - les données de la bataille pour la simulation (constructeurs de World, Effects et
//!   StageBattle, puis `simSetup.ts`), à partir des animations chargées.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use crate::random::Random;
use crate::setup::{
    AmmoDef, AnimRange, AttackEvent, Box4, FxKind, HitFx, HitParams, Kind, MagicDef, MagicHits, Rules, Setup, Slot, Sounds, SpellDef,
    SpellPart, Stage, StagePortal, StageUnit, StageWave, Variant,
};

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
    /// absentes pour les bâtiments (undefined en JavaScript : pas de résistance inscrite)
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
    /// réserve → niveau (texte) → unités
    pub wave_pools: HashMap<String, HashMap<String, Vec<String>>>,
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

// --- Types d'unités ------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct HitDef {
    pub frame: f64,
    pub max_targets: f64,
    pub mult: f64,
    pub effect: String,
    pub stun: f64,
    pub knock: f64,
    pub fatality: f64,
    pub fx: Option<HitFx>,
    pub sounds: Sounds,
}

#[derive(Clone, Debug)]
pub struct ShotDef {
    pub frame: f64,
    pub ammo: String,
    pub dy: f64,
    pub speed: f64,
    pub speed_rand: f64,
    pub aimed: bool,
}

/// Type d'unité de la simulation (`UnitType` de gameData.ts).
#[derive(Clone, Debug)]
pub struct UnitType {
    pub id: String,
    pub key: String,
    pub num: i64,
    pub symbol: String,
    pub name: String,
    pub hp: f64,
    pub attack: f64,
    pub attack_type: String,
    /// pixels par seconde
    pub speed: f64,
    pub cooldown: f64,
    pub spawn_delay: f64,
    pub pop: f64,
    pub resist: HashMap<String, f64>,
    pub elemental: String,
    pub guard: HashMap<String, f64>,
    pub hits: Vec<HitDef>,
    pub shots: Vec<ShotDef>,
    pub magic: Vec<f64>,
    pub sounds: Vec<(f64, String, f64)>,
    pub structure: bool,
    pub can_hit: bool,
    pub reduce_damage: f64,
    pub regen: f64,
    pub attack_building: f64,
    pub blood: String,
    pub name_id: String,
    pub size: String,
}

pub struct TotalStats {
    pub health: f64,
    pub attack: f64,
    pub elemental: String,
    pub resist: HashMap<String, f64>,
    pub pop: f64,
    pub speed: f64,
    pub reduce_damage: f64,
    pub regen: f64,
    pub attack_building: f64,
}

const RESISTS: [&str; 4] = ["strike", "slash", "pierce", "magic"];

fn row_resist(row: &UnitRow, r: &str) -> Option<f64> {
    match r {
        "strike" => row.resist_strike,
        "slash" => row.resist_slash,
        "pierce" => row.resist_pierce,
        _ => row.resist_magic,
    }
}

/// CharTotalStat.init après unlockAbilityPlayer : stats avec compétences et objet.
pub fn total_stats(data: &GameData, row: &UnitRow, bonus: Option<&PlayerBonus>) -> TotalStats {
    let ab: Vec<&AbilityRow> = bonus
        .map(|b| {
            b.abilities
                .iter()
                .filter_map(|id| data.abilities.iter().find(|a| a.id == *id))
                .collect()
        })
        .unwrap_or_default();
    let item_name = bonus
        .filter(|b| b.item != 0)
        .and_then(|b| data.items.iter().find(|it| it.id == b.item))
        .map(|it| it.ability_name_id.clone());
    let item_ab = item_name.and_then(|n| data.abilities.iter().find(|a| a.name_id == n));
    let mut all = ab.clone();
    if let Some(it) = item_ab {
        all.push(it);
    }
    let sum = |k: &str| all.iter().fold(0.0, |t, a| t + a.num(k));
    let mut health = (row.health + sum("health")).trunc();
    health = (health + health * sum("health_boost")).trunc();
    let mut attack = (row.attack + sum("attack")).trunc();
    attack = (attack + attack * sum("damage_mult")).trunc();
    let mut elemental = row.attack_elemental.clone().unwrap_or_default();
    for a in &all {
        if let Some(e) = a.text("attack_elemental") {
            elemental = e.to_string();
        }
    }
    let mut resist = HashMap::new();
    for r in RESISTS {
        let key = format!("resist_{r}");
        let mut v = row_resist(row, r);
        for a in &ab {
            let x = a.num(&key);
            if x != 0.0 {
                v = Some(x);
            }
        }
        // `it > undefined` est faux en JavaScript
        let it = item_ab.map_or(0.0, |a| a.num(&key));
        if it != 0.0 && v.is_some_and(|v| it > v) {
            v = Some(it);
        }
        if let Some(v) = v {
            resist.insert(r.to_string(), v);
        }
    }
    TotalStats {
        health,
        attack,
        elemental,
        resist,
        pop: row.pop + sum("pop"),
        speed: row.speed + sum("speed"),
        reduce_damage: sum("defense_mult"),
        regen: sum("health_regen"),
        attack_building: sum("attack_building"),
    }
}

/// `String(v ?? '')` de JavaScript.
fn js_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => {
            let f = n.as_f64().unwrap_or(0.0);
            if f.fract() == 0.0 && f.abs() < 1e21 {
                format!("{}", f as i64)
            } else {
                format!("{f}")
            }
        }
        Some(v) => v.to_string(),
    }
}

/// `Number(v ?? d)` de JavaScript.
fn js_number(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

/// Premier groupe de chiffres après `prefix` (suivi d'espaces) dans `s`, comme les expressions
/// rationnelles de gameData.ts ; `optional` : le préfixe peut manquer.
fn digits_after(s: &str, prefix: char, optional: bool) -> Option<f64> {
    let b = s.as_bytes();
    for i in 0..b.len() {
        let mut j = i;
        if b[j] == prefix as u8 {
            j += 1;
        } else if !optional {
            continue;
        }
        while j < b.len() && b[j].is_ascii_whitespace() {
            j += 1;
        }
        let start = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > start {
            return s[start..j].parse().ok();
        }
    }
    None
}

/// « clip.x - 60 » → -60 (`/([+-])\s*(\d+)/`).
fn signed_offset(v: Option<&Value>) -> f64 {
    let s = js_string(v);
    let b = s.as_bytes();
    for i in 0..b.len() {
        if b[i] == b'+' || b[i] == b'-' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            let start = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j > start {
                let n: f64 = s[start..j].parse().unwrap_or(0.0);
                return if b[i] == b'-' { -n } else { n };
            }
        }
    }
    0.0
}

/// Type d'unité à partir de son nom ; avec `bonus`, la version du joueur (clé « +nom »).
pub fn unit_type_from(data: &GameData, name: &str, bonus: Option<&PlayerBonus>) -> Result<UnitType, String> {
    let sym = data.unit_symbols.get(name);
    let base = sym.map_or(name, |s| s.base.as_str());
    let row = data
        .units
        .iter()
        .find(|u| u.name_id == base)
        .ok_or_else(|| format!("Unité inconnue : {name}"))?;
    let script = data.unit_scripts.get(name).or_else(|| data.unit_scripts.get(base));
    let events: &[ScriptEvent] = script.map_or(&[], |s| &s.events);
    let mut hits = Vec::new();
    for ev in events {
        let Some(h) = ev.actions.iter().find(|a| a.name == "setHitTest") else {
            continue;
        };
        let arg = |k: usize| h.args.get(k);
        let fxa = ev
            .actions
            .iter()
            .find(|a| a.name.ends_with("Effect") && a.name != "playSoundEffect");
        let fx = fxa.map(|a| HitFx {
            name: a.name.clone(),
            dx: signed_offset(a.args.first()),
            dy: signed_offset(a.args.get(1)),
            scale: js_number(a.args.get(2), 1.0),
        });
        let sounds: Sounds = ev
            .actions
            .iter()
            .filter(|a| a.name == "playSoundEffect" && a.on_hit)
            .map(|a| (js_string(a.args.first()), js_number(a.args.get(1), 1.0)))
            .collect();
        for &frame in &ev.frames {
            hits.push(HitDef {
                frame,
                max_targets: js_number(arg(2), 3.0),
                mult: js_number(arg(3), 1.0),
                effect: match arg(4) {
                    None | Some(Value::Null) => "stun".to_string(),
                    v => js_string(v),
                },
                stun: js_number(arg(5), 0.0),
                knock: js_number(arg(6), 0.0),
                fatality: js_number(arg(7), 0.0),
                fx: fx.clone(),
                sounds: sounds.clone(),
            });
        }
    }
    hits.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
    let mut shots = Vec::new();
    let mut magic = Vec::new();
    let mut sounds = Vec::new();
    for ev in events {
        for a in &ev.actions {
            if a.name == "castArrow" {
                let s2 = js_string(a.args.get(2));
                let s3 = js_string(a.args.get(3));
                let ammo = match a.args.first() {
                    Some(Value::String(s)) if !s.is_empty() => s.clone(),
                    Some(v @ Value::Number(_)) if v.as_f64() != Some(0.0) => js_string(Some(v)),
                    Some(Value::Bool(true)) => "true".into(),
                    _ => "ARROW".into(),
                };
                for &frame in &ev.frames {
                    shots.push(ShotDef {
                        frame,
                        ammo: ammo.clone(),
                        dy: -digits_after(&s2, '-', false).unwrap_or(0.0),
                        speed: digits_after(&s3, '=', true).unwrap_or(0.0),
                        speed_rand: digits_after(&s3, '*', false).unwrap_or(0.0),
                        aimed: a.args.get(4) == Some(&Value::Bool(true)),
                    });
                }
            } else if a.name == "castMagic" {
                magic.extend_from_slice(&ev.frames);
            }
        }
        for a in &ev.actions {
            if a.name == "playSoundEffect" && !a.on_hit {
                for &frame in &ev.frames {
                    sounds.push((frame, js_string(a.args.first()), js_number(a.args.get(1), 1.0)));
                }
            }
        }
    }
    let st = total_stats(data, row, bonus);
    let guard = HashMap::from([
        ("stun".to_string(), row.guard_stun),
        ("fly".to_string(), row.guard_fly),
        ("fatality".to_string(), row.guard_fatality),
        ("burn".to_string(), row.guard_burn),
        ("freeze".to_string(), row.guard_freeze),
        ("shock".to_string(), row.guard_shock),
        ("poison".to_string(), row.guard_poison),
    ]);
    Ok(UnitType {
        id: name.to_string(),
        key: if bonus.is_some() { format!("+{name}") } else { name.to_string() },
        num: row.id,
        symbol: sym.map_or_else(|| format!("{name}_mc"), |s| s.symbol.clone()),
        name: row.name_str.clone(),
        hp: st.health,
        attack: st.attack,
        attack_type: row.attack_type.clone(),
        speed: st.speed * FLASH_FPS,
        cooldown: row.wait_action,
        spawn_delay: row.wait_spawn,
        pop: st.pop,
        resist: st.resist,
        elemental: st.elemental,
        guard,
        hits,
        shots,
        magic,
        sounds,
        structure: !row.enable_move,
        can_hit: row.enable_hit,
        reduce_damage: st.reduce_damage,
        regen: st.regen,
        attack_building: st.attack_building,
        blood: row.blood_color.clone().unwrap_or_default(),
        name_id: row.name_id.clone(),
        size: row.unit_size.clone().unwrap_or_else(|| "medium".into()),
    })
}

// --- Tables des effets (effects.ts) --------------------------------------------------------

fn hp(max_targets: usize, mult: f64, effect: &str, impact: f64, push: f64, fatality: f64) -> HitParams {
    HitParams {
        max_targets,
        mult,
        effect: effect.into(),
        impact,
        push,
        fatality,
    }
}

fn snd(list: &[(&str, f64)]) -> Option<Sounds> {
    Some(list.iter().map(|(n, v)| (n.to_string(), *v)).collect())
}

/// Projectiles (Ammo/*.as).
pub fn ammo_table() -> HashMap<String, AmmoDef> {
    let a =
        |symbol: &str, gravity: f64, bomb: bool, elemental: &str, hit: HitParams, hit_frame: Option<f64>, sound: Option<Sounds>| AmmoDef {
            symbol: symbol.into(),
            gravity,
            bomb,
            elemental: elemental.into(),
            hit,
            hit_frame,
            sound,
        };
    HashMap::from([
        (
            "ARROW".into(),
            a(
                "arrow_mc",
                0.3,
                false,
                "",
                hp(1, 1.0, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_arrow2", 0.3)]),
            ),
        ),
        (
            "SPEAR".into(),
            a(
                "spear_mc",
                0.3,
                false,
                "",
                hp(1, 1.0, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_stab2", 0.3)]),
            ),
        ),
        (
            "STONE".into(),
            a(
                "stone_mc",
                0.3,
                false,
                "",
                hp(1, 0.4, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_stab2", 0.3), ("hit_strike4", 0.3)]),
            ),
        ),
        (
            "BOMB".into(),
            a(
                "bomb_mc",
                0.3,
                true,
                "",
                hp(3, 1.0, "fly", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_explode", 0.5), ("hit_strike", 0.5)]),
            ),
        ),
        (
            "BOMB_FIRE".into(),
            a(
                "bomb_fire_mc",
                2.0,
                true,
                "fire",
                hp(3, 1.0, "fly", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_explode", 0.4), ("hit_strike", 0.6)]),
            ),
        ),
        (
            "BOMB_ICE".into(),
            a(
                "bomb_ice_mc",
                2.0,
                true,
                "ice",
                hp(3, 1.0, "stun", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_strike", 0.6), ("se_ice", 0.6)]),
            ),
        ),
        (
            "BOMB_THUNDER".into(),
            a(
                "bomb_thunder_mc",
                2.0,
                true,
                "thunder",
                hp(3, 0.5, "stun", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_strike", 0.6), ("se_shock", 1.0)]),
            ),
        ),
    ])
}

/// Ordre des clés d'AMMO, de MAGIC et de SPELLS en TypeScript (ordre de chargement des effets).
const AMMO_ORDER: [&str; 7] = ["ARROW", "SPEAR", "STONE", "BOMB", "BOMB_FIRE", "BOMB_ICE", "BOMB_THUNDER"];
const MAGIC_ORDER: [&str; 5] = ["fire", "ice", "thunder", "poison", "dark"];
pub const SPELL_ORDER: [&str; 27] = [
    "s_firstaid",
    "s_heal",
    "s_heal2",
    "s_heal3",
    "s_heal4",
    "s_heal5",
    "s_rage",
    "s_regen",
    "s_shield",
    "s_arrow",
    "s_fire",
    "s_fire2",
    "s_fire3",
    "s_ice",
    "s_ice2",
    "s_thunder",
    "s_poison",
    "s_tornado",
    "s_meteor",
    "s_meteor2",
    "b_towerarrow",
    "b_towerfire",
    "b_towerice",
    "b_towerthunder",
    "b_altar",
    "b_wall",
    "b_castle",
];

/// Magies d'unités (castMagic → Ammo/Magic*.as).
pub fn magic_table() -> HashMap<String, MagicDef> {
    let m = |symbol: &str, at_caster: bool, hits: Vec<MagicHits>, cast: &[(&str, f64)]| MagicDef {
        symbol: symbol.into(),
        at_caster,
        hits,
        cast: snd(cast),
        sound: snd(&[(if symbol == "magic_thunder_mc" { "hit_strike" } else { "hit_stab3" }, 0.3)]),
    };
    let h = |frames: &[f64], hit: HitParams| MagicHits {
        frames: frames.to_vec(),
        hit,
    };
    HashMap::from([
        (
            "fire".into(),
            m(
                "magic_fire_mc",
                false,
                vec![h(&[6.0, 8.0, 10.0], hp(3, 0.4, "fly", 1.0, 3.0, 0.0))],
                &[("se_swoosh", 0.3)],
            ),
        ),
        (
            "ice".into(),
            m(
                "magic_ice_mc",
                false,
                vec![h(&[22.0, 29.0, 37.0], hp(3, 0.4, "stun", 1.0, 4.0, 0.0))],
                &[("se_ice", 0.3)],
            ),
        ),
        (
            "thunder".into(),
            m(
                "magic_thunder_mc",
                true,
                vec![h(&[8.0], hp(1, 0.5, "stun", 1.0, 7.0, 0.0))],
                &[("se_shock", 0.5)],
            ),
        ),
        (
            "poison".into(),
            m(
                "magic_poison_mc",
                false,
                vec![h(&[12.0, 15.0], hp(5, 0.5, "stun", 1.0, 2.0, 0.0))],
                &[("se_swoosh", 0.3)],
            ),
        ),
        (
            "dark".into(),
            m(
                "magic_dark_mc",
                false,
                vec![
                    h(&[5.0, 10.0], hp(4, 0.3, "stun", 1.0, 7.0, 0.0)),
                    h(&[22.0], hp(4, 0.4, "stun", 1.0, -6.0, 0.0)),
                ],
                &[("se_swoosh", 0.3)],
            ),
        ),
    ])
}

/// Sorts du joueur (SpellMgr.summonSpell → Spell/*.as), avec leurs sons.
pub fn spell_table() -> HashMap<String, SpellDef> {
    let one = || {
        vec![SpellPart {
            dx: 0.0,
            delay: 0.0,
            scale: 1.0,
        }]
    };
    let s = |kind: &str, symbol: &str, frames: &[f64], damage: f64, elemental: &str, hit: HitParams, parts: Vec<SpellPart>| SpellDef {
        kind: kind.into(),
        symbol: symbol.into(),
        frames: frames.to_vec(),
        damage,
        elemental: elemental.into(),
        hit,
        parts,
        building: None,
        cast: None,
        sound: None,
    };
    #[allow(clippy::too_many_arguments)]
    let dmg = |symbol: &str,
               damage: f64,
               frames: &[f64],
               mult: f64,
               effect: &str,
               elemental: &str,
               impact: f64,
               push: f64,
               fatality: f64,
               parts: Vec<SpellPart>| {
        s(
            "damage",
            symbol,
            frames,
            damage,
            elemental,
            hp(11, mult, effect, impact, push, fatality),
            parts,
        )
    };
    let heal = |power: f64| s("heal", "spell_heal_mc", &[34.0], power, "", hp(11, 1.0, "", 0.0, 0.0, 0.0), one());
    let buff = |kind: &str, symbol: &str, frame: f64| s(kind, symbol, &[frame], 0.0, "", hp(11, 1.0, "", 0.0, 0.0, 0.0), one());
    // écarts des météores : tirés une fois avec une graine fixe (comme effects.ts)
    let mut spread = Random::new(5);
    let mut meteors = |n: usize| {
        (0..n)
            .map(|k| SpellPart {
                dx: -50.0 + spread.next() * 100.0,
                delay: k as f64 * 20.0,
                scale: 1.0,
            })
            .collect::<Vec<_>>()
    };
    let build = |b: &str| SpellDef {
        building: Some(b.into()),
        ..s("build", "", &[], 0.0, "", hp(0, 0.0, "", 0.0, 0.0, 0.0), one())
    };
    let fire = [17.0, 23.0, 28.0, 33.0];
    let p = |dx: f64, delay: f64, scale: f64| SpellPart { dx, delay, scale };
    let meteor3 = meteors(3);
    let meteor5 = meteors(5);
    let mut t: Vec<(&str, SpellDef)> = vec![
        ("s_firstaid", buff("firstaid", "spell_firstaid_mc", 25.0)),
        ("s_heal", heal(100.0)),
        ("s_heal2", heal(320.0)),
        ("s_heal3", heal(750.0)),
        ("s_heal4", heal(1600.0)),
        ("s_heal5", heal(3500.0)),
        ("s_rage", buff("rage", "spell_rage_mc", 44.0)),
        ("s_regen", buff("regen", "spell_regen_mc", 48.0)),
        ("s_shield", buff("shield", "spell_shield_mc", 49.0)),
        (
            "s_arrow",
            s("arrows", "spell_arrow_mc", &[], 20.0, "", hp(1, 1.0, "stun", 1.0, 0.0, 0.0), one()),
        ),
        (
            "s_fire",
            dmg("spell_fire_mc", 500.0, &fire, 0.3, "fly", "fire", 0.8, 2.0, 0.5, one()),
        ),
        (
            "s_fire2",
            dmg(
                "spell_fire_mc",
                500.0,
                &fire,
                0.3,
                "fly",
                "fire",
                0.8,
                2.0,
                0.5,
                vec![p(-100.0, 20.0, 1.0), p(0.0, 0.0, 1.0), p(100.0, 40.0, 1.0)],
            ),
        ),
        (
            "s_fire3",
            dmg(
                "spell_fire_mc",
                500.0,
                &fire,
                0.3,
                "fly",
                "fire",
                0.8,
                2.0,
                0.5,
                vec![
                    p(-200.0, 60.0, 1.0),
                    p(-100.0, 20.0, 1.0),
                    p(0.0, 0.0, 1.0),
                    p(100.0, 40.0, 1.0),
                    p(200.0, 80.0, 1.0),
                ],
            ),
        ),
        (
            "s_ice",
            dmg("spell_ice_mc", 650.0, &[25.0, 30.0, 42.0], 0.4, "stun", "ice", 1.0, 2.0, 0.2, one()),
        ),
        (
            "s_ice2",
            dmg(
                "spell_ice_mc",
                650.0,
                &[25.0, 30.0, 42.0],
                0.4,
                "stun",
                "ice",
                1.0,
                2.0,
                0.2,
                vec![p(0.0, 0.0, 2.0)],
            ),
        ),
        (
            "s_thunder",
            dmg(
                "spell_thunder_mc",
                700.0,
                &[6.0, 10.0, 14.0],
                0.35,
                "stun",
                "thunder",
                0.9,
                3.0,
                0.7,
                one(),
            ),
        ),
        (
            "s_poison",
            dmg("spell_poison_mc", 300.0, &[33.0], 1.0, "stun", "poison", 1.0, 3.0, 0.0, one()),
        ),
        (
            "s_tornado",
            SpellDef {
                kind: "tornado".into(),
                ..dmg("spell_tornado_mc", 120.0, &[29.0, 33.0], 0.5, "fly", "", 0.8, 2.0, 0.5, one())
            },
        ),
        (
            "s_meteor",
            SpellDef {
                kind: "meteor".into(),
                ..dmg(
                    "spell_meteor_mc",
                    800.0,
                    &[16.0, 19.0, 22.0, 25.0, 28.0, 31.0],
                    0.2,
                    "fly",
                    "fire",
                    0.8,
                    2.0,
                    0.5,
                    meteor3,
                )
            },
        ),
        (
            "s_meteor2",
            SpellDef {
                kind: "meteor".into(),
                ..dmg(
                    "spell_meteor_mc",
                    800.0,
                    &[16.0, 19.0, 22.0, 25.0, 28.0, 31.0],
                    0.2,
                    "fly",
                    "fire",
                    0.8,
                    2.0,
                    0.5,
                    meteor5,
                )
            },
        ),
        ("b_towerarrow", build("towerarrow")),
        ("b_towerfire", build("towerfire")),
        ("b_towerice", build("towerice")),
        ("b_towerthunder", build("towerthunder")),
        ("b_altar", build("altar")),
        ("b_wall", build("wall")),
        ("b_castle", build("castle")),
    ];
    // sons au lancement / à l'impact ; les variantes (Feu 2, Soins 3…) prennent ceux du sort de base
    let sounds = |name: &str| -> Option<(Sounds, Sounds)> {
        let l = |v: &[(&str, f64)]| v.iter().map(|(n, x)| (n.to_string(), *x)).collect::<Sounds>();
        let strike = || l(&[("hit_strike", 0.5)]);
        Some(match name {
            "s_firstaid" => (l(&[("hit_heal", 0.3)]), vec![]),
            "s_heal" => (l(&[("se_heal2", 1.0)]), vec![]),
            "s_rage" => (l(&[("se_rage2", 1.0)]), vec![]),
            "s_regen" => (l(&[("se_regen2", 1.0)]), vec![]),
            "s_shield" => (l(&[("se_shield2", 1.0)]), vec![]),
            "s_fire" => (l(&[("se_fire", 1.0)]), strike()),
            "s_ice" => (l(&[("se_ice2", 1.0)]), strike()),
            "s_thunder" => (l(&[("se_thunder", 1.0), ("hit_thunder", 1.0)]), strike()),
            "s_poison" => (l(&[("se_poison", 1.0), ("hit_poison", 1.0)]), strike()),
            "s_tornado" => (l(&[("se_tornado", 1.0), ("se_tornado2", 1.0)]), strike()),
            "s_meteor" => (l(&[("se_meteor", 0.5)]), l(&[("hit_meteor", 1.0), ("hit_strike", 0.5)])),
            "s_arrow" => (l(&[("se_shoot", 0.6)]), l(&[("hit_arrow2", 0.3)])),
            _ => return None,
        })
    };
    for (name, def) in &mut t {
        if let Some((cast, sound)) = sounds(name).or_else(|| sounds(name.trim_end_matches(|c: char| c.is_ascii_digit()))) {
            def.cast = Some(cast);
            def.sound = Some(sound);
        }
    }
    t.into_iter().map(|(n, d)| (n.to_string(), d)).collect()
}

/// Impacts visuels (EffectManager), dans l'ordre de effects.ts.
pub const HIT_FX: [(&str, &str); 7] = [
    ("slashEffect", "hit_slash_mc"),
    ("pierceEffect", "hit_pierce_mc"),
    ("strikeEffect", "hit_strike_mc"),
    ("crushEffect", "hit_crush_mc"),
    ("fatalEffect", "hit_fatal_mc"),
    ("magicEffect", "hit_magic_mc"),
    ("impactEffect", "hit_impact_mc"),
];

/// Sang : giclée, grande giclée, flaque, selon la couleur.
pub const BLOOD: [(&str, [&str; 3]); 3] = [
    ("red", ["blood_spurt_mc", "blood_spurt2_mc", "blood_splat_mc"]),
    (
        "purple",
        ["blood_spurt_purple_mc", "blood_spurt2_purple_mc", "blood_splat_purple_mc"],
    ),
    ("black", ["blood_spurt_black_mc", "blood_spurt2_black_mc", "blood_splat_black_mc"]),
];

/// Morceaux du corps (bodyBreakPart) : préfixe par name_id.
const BODY_PARTS: [(&str, &str); 15] = [
    ("anubis", "anubis"),
    ("elf", "archer"),
    ("hobbit", "hobbit"),
    ("dwarf", "dwarf"),
    ("vampire", "vampire"),
    ("valkyrie", "valkyrie"),
    ("cavalry", "cavalry"),
    ("centaurion", "centaur"),
    ("dwarfenginer", "dwarfenginer"),
    ("goblin", "goblin"),
    ("succubus", "succubus"),
    ("tank", "tank"),
    ("taurus", "taurus"),
    ("witch", "witch"),
    ("wizard", "wizard"),
];

pub fn body_part_symbols(name_id: &str) -> Vec<String> {
    BODY_PARTS
        .iter()
        .find(|(n, _)| *n == name_id)
        .map(|(_, p)| (0..3).map(|k| format!("{p}_part{k}")).collect())
        .unwrap_or_default()
}

/// Barres de vie (drawWorld.ts).
pub const HEALTH_BAR_SYMBOLS: [&str; 4] = ["hbar_back", "hbar_frame", "hbar_ally", "hbar_enemy"];

/// Météo du décor (weather.ts) : 1 neige, 2 pluie, 3 pluie de sang.
pub fn weather_symbol(variant: f64) -> Option<&'static str> {
    match variant as i64 {
        1 => Some("snow_particle_mc"),
        2 => Some("rain_drop_mc"),
        3 => Some("blood_drop_mc"),
        _ => None,
    }
}

// --- Préparation d'une bataille (stage.ts) -------------------------------------------------

/// Bâtiments invocables par les sorts b_*.
const BUILDINGS: [&str; 6] = ["towerarrow", "towerfire", "towerice", "towerthunder", "wall", "altar"];
pub const START_FLAG: f64 = 100.0;

/// Ensemble ordonné (Set de JavaScript).
fn add_unique(v: &mut Vec<String>, s: &str) {
    if !v.iter().any(|x| x == s) {
        v.push(s.to_string());
    }
}

/// Noms des unités d'un niveau : héros, formation, ennemis placés, portails, réserves.
fn stage_unit_names(data: &GameData, stage: &StageData, hero: &str, formation: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    add_unique(&mut names, hero);
    for n in formation {
        add_unique(&mut names, n);
    }
    for u in &stage.units {
        add_unique(&mut names, &u.unit);
    }
    for p in &stage.portals {
        add_unique(&mut names, &p.kind);
    }
    let pools = stage
        .portals
        .iter()
        .map(|p| (&p.spawn, p.level))
        .chain(stage.waves.iter().map(|w| (&w.pool, w.level)));
    for (pool, level) in pools {
        for v in data
            .wave_pools
            .get(pool)
            .and_then(|p| p.get(&crate::setup::js_key(level)))
            .into_iter()
            .flatten()
        {
            add_unique(&mut names, data.enemy_variants.get(v).map_or(v, |e| &e.unit));
        }
    }
    names
}

pub fn stage_data(data: &GameData, id: i64) -> Result<&StageData, String> {
    data.stages
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Niveau inconnu : {id}"))
}

/// Ce qu'un niveau doit charger (requiredAssets) : symboles et décor.
pub fn required_assets(
    data: &GameData,
    stage_id: i64,
    hero: &str,
    formation: &[String],
    spells: &[String],
) -> Result<(Vec<String>, String), String> {
    let stage = stage_data(data, stage_id)?;
    let mut names = stage_unit_names(data, stage, hero, formation);
    let spell_table = spell_table();
    for sp in spells {
        if let Some(b) = spell_table.get(sp).and_then(|s| s.building.clone()) {
            add_unique(&mut names, &b);
        }
    }
    let mut symbols: Vec<String> = Vec::new();
    for (_, s) in HIT_FX {
        add_unique(&mut symbols, s);
    }
    for s in HEALTH_BAR_SYMBOLS {
        add_unique(&mut symbols, s);
    }
    add_unique(&mut symbols, "blood_explode_mc");
    let (ammo, magic) = (ammo_table(), magic_table());
    let mut bloods: Vec<String> = Vec::new();
    for n in &names {
        let Ok(t) = unit_type_from(data, n, None) else { continue };
        add_unique(&mut symbols, &t.symbol);
        if !t.blood.is_empty() {
            add_unique(&mut bloods, &t.blood);
        }
        for p in body_part_symbols(&t.name_id) {
            add_unique(&mut symbols, &p);
        }
        for shot in &t.shots {
            add_unique(&mut symbols, &ammo.get(&shot.ammo).unwrap_or(&ammo["ARROW"]).symbol);
        }
        if !t.magic.is_empty() {
            let player = n == hero || formation.contains(n);
            if player {
                for k in MAGIC_ORDER {
                    add_unique(&mut symbols, &magic[k].symbol);
                }
            } else {
                add_unique(&mut symbols, &magic.get(&t.elemental).unwrap_or(&magic["dark"]).symbol);
            }
        }
    }
    for sp in spells {
        if let Some(s) = spell_table.get(sp).filter(|s| !s.symbol.is_empty()) {
            add_unique(&mut symbols, &s.symbol);
        }
    }
    for (_, list) in BLOOD {
        for b in list {
            let used = bloods.iter().any(|c| {
                if c == "red" {
                    !b.contains("_purple_") && !b.contains("_black_")
                } else {
                    b.contains(&format!("_{c}_"))
                }
            });
            if used {
                add_unique(&mut symbols, b);
            }
        }
    }
    if let Some(w) = weather_symbol(stage.background_variant.unwrap_or(0.0)) {
        add_unique(&mut symbols, w);
    }
    let bg = if stage.background.is_empty() {
        "forest".to_string()
    } else {
        stage.background.clone()
    };
    Ok((symbols, bg))
}

/// Ce que la simulation lit d'une animation chargée (planche d'un symbole).
pub struct AnimInfo {
    pub anims: HashMap<String, AnimRange>,
    pub frames: usize,
    pub body: Box4,
    pub reach: Box4,
    pub hit_boxes: Vec<Option<Box4>>,
}

/// Ce que la partie apporte : héros, formation, compétences et objets.
pub struct BattleParty<'a> {
    pub hero: &'a str,
    pub formation: &'a [String],
    pub bonus: &'a dyn Fn(&str) -> Option<PlayerBonus>,
}

/// Résultat de la préparation : les données de la simulation, et pour le jeu le type de chaque
/// sorte d'unité (même ordre que `setup.kinds`), le symbole de chaque effet et le niveau.
pub struct Prepared {
    pub setup: Setup,
    pub types: Vec<UnitType>,
    pub stage: StageData,
}

/// Données de la bataille (constructeurs de World, Effects, StageBattle, puis simSetup), à
/// partir des animations chargées (`anim(symbole)`, None si absent) et de la cadence des planches.
pub fn prepare_battle(
    data: &GameData,
    stage_id: i64,
    party: &BattleParty,
    fps: f64,
    anim: &dyn Fn(&str) -> Option<AnimInfo>,
) -> Result<Prepared, String> {
    let stage = stage_data(data, stage_id)?.clone();
    let mut names = stage_unit_names(data, &stage, party.hero, party.formation);
    for b in BUILDINGS {
        add_unique(&mut names, b);
    }
    let mut types: Vec<UnitType> = names.iter().filter_map(|n| unit_type_from(data, n, None).ok()).collect();
    let mut player = Vec::new();
    add_unique(&mut player, party.hero);
    for n in party.formation {
        add_unique(&mut player, n);
    }
    for n in &player {
        let bonus = (party.bonus)(n).unwrap_or_default();
        if let Ok(t) = unit_type_from(data, n, Some(&bonus)) {
            types.push(t);
        }
    }
    let mut kinds = Vec::new();
    let mut available = Vec::new();
    for t in types {
        let Some(a) = anim(&t.symbol) else {
            if !BUILDINGS.contains(&t.id.as_str()) {
                log::warn!("Unité non chargée, ignorée : {} ({})", t.id, t.symbol);
            }
            continue;
        };
        kinds.push(world_kind(&t, &a, fps));
        available.push(t);
    }
    let hero_key = format!("+{}", party.hero);
    if !available.iter().any(|t| t.key == hero_key) {
        return Err(format!("Héros non chargé : {}", party.hero));
    }
    let slots = party
        .formation
        .iter()
        .take(6)
        .enumerate()
        .filter_map(|(n, name)| {
            let k = available.iter().position(|t| t.key == format!("+{name}"))?;
            Some(Slot {
                kind: k,
                group: 10 + n as u8,
                pop: available[k].pop,
                spawn_delay: available[k].spawn_delay,
            })
        })
        .collect();
    let (ammo, magic, spells) = (ammo_table(), magic_table(), spell_table());
    // effets : dans l'ordre de effects.ts, ceux qui sont chargés
    let mut fx_names = Vec::new();
    for k in AMMO_ORDER {
        add_unique(&mut fx_names, &ammo[k].symbol);
    }
    for k in MAGIC_ORDER {
        add_unique(&mut fx_names, &magic[k].symbol);
    }
    for k in SPELL_ORDER {
        if !spells[k].symbol.is_empty() {
            add_unique(&mut fx_names, &spells[k].symbol);
        }
    }
    for (_, s) in HIT_FX {
        add_unique(&mut fx_names, s);
    }
    for (_, list) in BLOOD {
        for b in list {
            add_unique(&mut fx_names, b);
        }
    }
    for (n, _) in BODY_PARTS {
        for p in body_part_symbols(n) {
            add_unique(&mut fx_names, &p);
        }
    }
    add_unique(&mut fx_names, "blood_explode_mc");
    let fx_kinds = fx_names
        .iter()
        .filter_map(|name| {
            let a = anim(name)?;
            let all = a.anims.get("all").copied().unwrap_or(AnimRange {
                start: 0.0,
                length: a.frames as f64,
            });
            Some(FxKind {
                name: name.clone(),
                all,
                boom: a.anims.get("destroy").copied(),
                frames: a.frames,
                reach: Some(a.reach),
                hit_boxes: a.hit_boxes,
            })
        })
        .collect();
    // réserves et variantes du niveau
    let mut pools: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
    let mut variants = HashMap::new();
    for (pool, level) in stage
        .portals
        .iter()
        .map(|p| (&p.spawn, p.level))
        .chain(stage.waves.iter().map(|w| (&w.pool, w.level)))
    {
        let key = crate::setup::js_key(level);
        let Some(list) = data.wave_pools.get(pool).and_then(|p| p.get(&key)) else {
            continue;
        };
        pools.entry(pool.clone()).or_default().insert(key, list.clone());
        for v in list {
            if let Some(e) = data.enemy_variants.get(v) {
                variants.insert(
                    v.clone(),
                    Variant {
                        unit: e.unit.clone(),
                        hp: e.hp,
                        attack: e.attack,
                        scale: e.scale,
                    },
                );
            }
        }
    }
    let setup = Setup {
        fps,
        length: stage.length,
        mana_max: 100.0,
        rules: Rules {
            MAX_BUILDINGS: 4.0,
            BUILD_GROUP: 2,
            HERO_GROUP: 1,
            START_FLAG,
            WAVE_GROUP: 90,
            PORTAL_MAX: 10.0,
            WAVE_MAX: 25.0,
            HOLD_IN_REACH: true,
            CAVE_EXIT: true,
            CAVE_ALWAYS: true,
        },
        hero: hero_key,
        slots,
        kinds,
        fx_kinds,
        ammo,
        magic,
        spells,
        hit_fx: HIT_FX.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        blood: BLOOD.iter().map(|(k, v)| (k.to_string(), v.map(String::from))).collect(),
        stage: Stage {
            units: stage.units.clone(),
            portals: stage.portals.clone(),
            waves: stage.waves.clone(),
        },
        pools,
        variants,
    };
    Ok(Prepared {
        setup,
        types: available,
        stage,
    })
}

const ANIM_NAMES: [&str; 8] = ["standby", "move", "attack", "hit", "dead", "fly", "recover", "hit_stun"];

/// Une sorte d'unité de World (constructeur de world.ts) : animations, événements d'attaque.
fn world_kind(t: &UnitType, a: &AnimInfo, fps: f64) -> Kind {
    let get = |n: &str| a.anims.get(n).copied();
    let fallback = || {
        get("standby")
            .or_else(|| get("all"))
            .unwrap_or(AnimRange { start: 0.0, length: 1.0 })
    };
    let anims = ANIM_NAMES
        .iter()
        .enumerate()
        .map(|(k, n)| {
            get(n)
                .or_else(|| get(if k >= 5 { "hit" } else { "standby" }))
                .unwrap_or_else(fallback)
        })
        .collect();
    let atk = get("attack")
        .or_else(|| get("standby"))
        .or_else(|| get("all"))
        .unwrap_or(AnimRange { start: 0.0, length: 1.0 });
    let rel = |frame: f64| (frame - 1.0 - atk.start) / fps;
    let mut events: Vec<AttackEvent> = Vec::new();
    for h in &t.hits {
        events.push(AttackEvent::Hit {
            time: rel(h.frame),
            hit: HitParams {
                max_targets: h.max_targets as usize,
                mult: h.mult,
                effect: h.effect.clone(),
                impact: h.stun,
                push: h.knock,
                fatality: h.fatality,
            },
            area: a.hit_boxes.get((h.frame - 1.0) as usize).copied().flatten().unwrap_or(a.reach),
            fx: h.fx.clone(),
            sounds: Some(h.sounds.clone()),
        });
    }
    for s in &t.shots {
        events.push(AttackEvent::Shot {
            time: rel(s.frame),
            ammo: s.ammo.clone(),
            dy: s.dy,
            speed: s.speed,
            speed_rand: s.speed_rand,
            aimed: s.aimed,
        });
    }
    for &f in &t.magic {
        events.push(AttackEvent::Magic { time: rel(f) });
    }
    for (f, name, volume) in &t.sounds {
        events.push(AttackEvent::Sound {
            time: rel(*f),
            name: name.clone(),
            volume: *volume,
        });
    }
    events.retain(|e| e.time() >= 0.0);
    events.sort_by(|x, y| x.time().partial_cmp(&y.time()).unwrap());
    Kind {
        key: t.key.clone(),
        hp: t.hp,
        attack: t.attack,
        attack_type: t.attack_type.clone(),
        speed: t.speed,
        cooldown: t.cooldown,
        resist: t.resist.clone(),
        elemental: t.elemental.clone(),
        guard: t.guard.clone(),
        structure: t.structure,
        can_hit: t.can_hit,
        reduce_damage: t.reduce_damage,
        regen: t.regen,
        attack_building: t.attack_building,
        blood: t.blood.clone(),
        size: t.size.clone(),
        body_parts: body_part_symbols(&t.name_id),
        attacks: events.iter().any(|e| !matches!(e, AttackEvent::Sound { .. })),
        ranged: events
            .iter()
            .any(|e| matches!(e, AttackEvent::Shot { .. } | AttackEvent::Magic { .. })),
        anims,
        body: a.body,
        reach: a.reach,
        events,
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

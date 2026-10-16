//! Types d'unités : statistiques avec compétences et objet, et ce qu'en tire la simulation
//! (coups, tirs, magies, sons), lu des scripts d'attaque extraits du jeu Flash.

use super::*;

#[derive(Clone, Debug)]
pub struct HitDef {
    pub frame: f64,
    pub max_targets: f64,
    pub mult: f64,
    pub effect: HitEffect,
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

/// Type d'unité, avec ce qu'en tire la simulation.
#[derive(Clone, Debug)]
pub struct UnitType {
    pub id: String,
    pub key: String,
    pub num: i64,
    pub symbol: String,
    pub name: String,
    pub hp: f64,
    pub attack: f64,
    pub attack_type: AttackType,
    /// pixels par seconde
    pub speed: f64,
    pub cooldown: f64,
    pub spawn_delay: f64,
    pub pop: f64,
    pub resist: Resists,
    pub elemental: Element,
    pub guard: Guards,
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
    pub elemental: Element,
    pub resist: Resists,
    pub pop: f64,
    pub speed: f64,
    pub reduce_damage: f64,
    pub regen: f64,
    pub attack_building: f64,
}

pub(super) fn row_resist(row: &UnitRow, t: AttackType) -> Option<f64> {
    match t {
        AttackType::None => None,
        AttackType::Strike => row.resist_strike,
        AttackType::Slash => row.resist_slash,
        AttackType::Pierce => row.resist_pierce,
        AttackType::Magic => row.resist_magic,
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
    let mut elemental = Element::parse(row.attack_elemental.as_deref().unwrap_or_default());
    for a in &all {
        if let Some(e) = a.text("attack_elemental") {
            elemental = Element::parse(e);
        }
    }
    let mut resist = Resists::default();
    for t in AttackType::ALL {
        let key = format!("resist_{}", t.name());
        let mut v = row_resist(row, t);
        for a in &ab {
            let x = a.num(&key);
            if x != 0.0 {
                v = Some(x);
            }
        }
        // un objet ne remplace pas une résistance absente
        let it = item_ab.map_or(0.0, |a| a.num(&key));
        if it != 0.0 && v.is_some_and(|v| it > v) {
            v = Some(it);
        }
        resist.set(t, v);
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

/// Argument d'un script d'attaque lu comme texte : rien → vide, nombre entier sans décimale.
pub(super) fn arg_text(v: Option<&Value>) -> String {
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

/// Argument d'un script d'attaque lu comme nombre : rien → d, texte vide → 0, illisible → NaN.
pub(super) fn arg_number(v: Option<&Value>, d: f64) -> f64 {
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

/// Premier groupe de chiffres après `prefix` (suivi d'espaces) dans `s` ; `optional` : le
/// préfixe peut manquer.
pub(super) fn digits_after(s: &str, prefix: char, optional: bool) -> Option<f64> {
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
pub(super) fn signed_offset(v: Option<&Value>) -> f64 {
    let s = arg_text(v);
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
            scale: arg_number(a.args.get(2), 1.0),
        });
        let sounds: Sounds = ev
            .actions
            .iter()
            .filter(|a| a.name == "playSoundEffect" && a.on_hit)
            .map(|a| (arg_text(a.args.first()), arg_number(a.args.get(1), 1.0)))
            .collect();
        for &frame in &ev.frames {
            hits.push(HitDef {
                frame,
                max_targets: arg_number(arg(2), 3.0),
                mult: arg_number(arg(3), 1.0),
                effect: match arg(4) {
                    None | Some(Value::Null) => HitEffect::Stun,
                    v => HitEffect::parse(&arg_text(v)),
                },
                stun: arg_number(arg(5), 0.0),
                knock: arg_number(arg(6), 0.0),
                fatality: arg_number(arg(7), 0.0),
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
                let s2 = arg_text(a.args.get(2));
                let s3 = arg_text(a.args.get(3));
                let ammo = match a.args.first() {
                    Some(Value::String(s)) if !s.is_empty() => s.clone(),
                    Some(v @ Value::Number(_)) if v.as_f64() != Some(0.0) => arg_text(Some(v)),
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
                    sounds.push((frame, arg_text(a.args.first()), arg_number(a.args.get(1), 1.0)));
                }
            }
        }
    }
    let st = total_stats(data, row, bonus);
    let guard = Guards {
        stun: row.guard_stun,
        fly: row.guard_fly,
        fatality: row.guard_fatality,
        burn: row.guard_burn,
        freeze: row.guard_freeze,
        shock: row.guard_shock,
        poison: row.guard_poison,
    };
    Ok(UnitType {
        id: name.to_string(),
        key: if bonus.is_some() { format!("+{name}") } else { name.to_string() },
        num: row.id,
        symbol: sym.map_or_else(|| format!("{name}_mc"), |s| s.symbol.clone()),
        name: row.name_str.clone(),
        hp: st.health,
        attack: st.attack,
        attack_type: AttackType::parse(&row.attack_type),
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

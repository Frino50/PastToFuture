//! Types d'unités : statistiques avec compétences et objet, et ce qu'en tire la simulation
//! (coups, tirs, magies, sons), image par image.

use super::*;

#[derive(Clone, Debug)]
pub struct HitDef {
    pub frame: f64,
    pub area: HitArea,
    pub max_targets: usize,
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
    /// soins : image, PV
    pub heals: Vec<(f64, f64)>,
    pub spawns: Option<SpawnData>,
    /// marche par à-coups et élans : première et dernière image, px par image
    pub walk: Vec<(f64, f64, f64)>,
    pub dashes: Vec<(f64, f64, f64)>,
    pub dies: Vec<f64>,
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

/// Type d'unité à partir de son nom ; avec `bonus`, la version du joueur (clé « +nom »).
pub fn unit_type_from(data: &GameData, name: &str, bonus: Option<&PlayerBonus>) -> Result<UnitType, String> {
    let kind = data.kinds.get(name);
    let base = data.base_of(name);
    let row = data
        .units
        .iter()
        .find(|u| u.name_id == base)
        .ok_or_else(|| format!("Unité inconnue : {name}"))?;
    let sounds_of = |list: &[SoundData]| -> Sounds { list.iter().map(|s| (s.name.clone(), s.volume)).collect() };
    let mut hits: Vec<HitDef> = kind
        .into_iter()
        .flat_map(|k| &k.hits)
        .flat_map(|h| {
            h.frames.iter().map(move |&frame| HitDef {
                frame,
                area: h.area,
                max_targets: h.targets,
                mult: h.mult,
                effect: h.effect,
                stun: h.stun,
                knock: h.knock,
                fatality: h.fatality,
                fx: h.fx.clone(),
                sounds: sounds_of(&h.sounds),
            })
        })
        .collect();
    hits.sort_by(|a, b| a.frame.total_cmp(&b.frame));
    let shots = kind
        .into_iter()
        .flat_map(|k| &k.shots)
        .flat_map(|s| {
            s.frames.iter().map(move |&frame| ShotDef {
                frame,
                ammo: s.ammo.clone(),
                dy: s.dy,
                speed: s.speed,
                speed_rand: s.speed_random,
                aimed: s.aimed,
            })
        })
        .collect();
    let magic = kind.map(|k| k.magic.clone()).unwrap_or_default();
    let spans = |list: &[DashData]| list.iter().map(|d| (d.frames[0], d.frames[1], d.speed)).collect::<Vec<_>>();
    let walk = kind.map(|k| spans(&k.walk)).unwrap_or_default();
    let dashes = kind.map(|k| spans(&k.dashes)).unwrap_or_default();
    let dies = kind.map(|k| k.dies.clone()).unwrap_or_default();
    let heals = kind
        .into_iter()
        .flat_map(|k| &k.heals)
        .flat_map(|h| h.frames.iter().map(move |&f| (f, h.amount)))
        .collect();
    let spawns = kind.and_then(|k| k.spawns.clone());
    let sounds = kind
        .into_iter()
        .flat_map(|k| &k.sounds)
        .flat_map(|s| s.frames.iter().map(move |&frame| (frame, s.name.clone(), s.volume)))
        .collect();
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
        symbol: kind.map_or_else(|| format!("{name}_mc"), |k| k.symbol.clone()),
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
        heals,
        spawns,
        walk,
        dashes,
        dies,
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

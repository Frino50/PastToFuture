//! Types d'unités : statistiques avec compétences et objet, et ce qu'en tire la simulation
//! (coups, tirs, magies, sons), image par image.

use super::*;

#[derive(Clone, Debug)]
pub struct HitDef {
    pub frame: f64,
    pub area: HitArea,
    pub hit: HitParams,
    pub fx: Option<HitFx>,
    pub sounds: Sounds,
}

#[derive(Clone, Debug)]
pub struct ShotDef {
    pub frame: f64,
    pub ammo: String,
    pub dx: f64,
    pub dy: f64,
    pub speed: f64,
    pub speed_rand: f64,
    pub aimed: bool,
    pub lift: Option<f64>,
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
    pub cave: bool,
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
    pub size: Size,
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
    let sum = |f: fn(&StatBonus) -> f64| all.iter().fold(0.0, |t, a| t + f(&a.bonus));
    let mut health = (row.health + sum(|b| b.health)).trunc();
    health = (health + health * sum(|b| b.health_boost)).trunc();
    let mut attack = (row.attack + sum(|b| b.attack)).trunc();
    attack = (attack + attack * sum(|b| b.damage_mult)).trunc();
    // le dernier élément donné l'emporte
    let elemental = all
        .iter()
        .rev()
        .find_map(|a| a.bonus.attack_elemental)
        .unwrap_or(row.attack_elemental);
    let mut resist = Resists::default();
    for t in AttackType::ALL {
        let mut v = row_resist(row, t);
        for a in &ab {
            let x = a.bonus.resist(t);
            if x != 0.0 {
                v = Some(x);
            }
        }
        // un objet ne remplace pas une résistance absente
        let it = item_ab.map_or(0.0, |a| a.bonus.resist(t));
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
        pop: row.pop + sum(|b| b.pop),
        speed: row.speed + sum(|b| b.speed),
        reduce_damage: sum(|b| b.defense_mult),
        regen: sum(|b| b.health_regen),
        attack_building: sum(|b| b.attack_building),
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
    let mut hits: Vec<HitDef> = kind
        .into_iter()
        .flat_map(|k| &k.hits)
        .flat_map(|h| {
            h.frames.iter().map(move |&frame| HitDef {
                frame,
                area: h.area,
                hit: h.hit,
                fx: h.fx.clone(),
                sounds: h.sounds.clone(),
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
                dx: s.dx,
                dy: s.dy,
                speed: s.speed,
                speed_rand: s.speed_random,
                aimed: s.aimed,
                lift: s.lift,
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
    let cave = kind.is_some_and(|k| k.cave);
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
        attack_type: row.attack_type,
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
        cave,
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
        size: row.unit_size,
    })
}

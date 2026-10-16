//! Préparation d'une bataille : symboles à charger pour un niveau, puis réglages de la
//! simulation à partir des animations chargées.

use super::*;

/// Bâtiments invocables par les sorts b_*.
pub(super) const BUILDINGS: [&str; 7] = ["towerarrow", "towerfire", "towerice", "towerthunder", "wall", "altar", "castle"];
pub const START_FLAG: f64 = 100.0;

/// Liste sans doublons, dans l'ordre d'ajout.
pub(super) fn add_unique(v: &mut Vec<String>, s: &str) {
    if !v.iter().any(|x| x == s) {
        v.push(s.to_string());
    }
}

/// Ajoute les unités qui sortent des bâtiments de la liste (hobbits ou gobelins des châteaux).
pub(super) fn add_spawned(data: &GameData, names: &mut Vec<String>) {
    let spawned: Vec<String> = names
        .iter()
        .filter_map(|n| data.kinds.get(n)?.spawns.as_ref().map(|s| s.unit.clone()))
        .collect();
    for s in spawned {
        add_unique(names, &s);
    }
}

/// Noms des unités d'un niveau : héros, formation, ennemis placés, portails, réserves.
pub(super) fn stage_unit_names(data: &GameData, stage: &StageData, hero: &str, formation: &[String]) -> Vec<String> {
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
        for v in data.wave_pools.get(pool).and_then(|p| p.get(&level)).into_iter().flatten() {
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
    add_spawned(data, &mut names);
    let mut symbols: Vec<String> = Vec::new();
    for m in HitMark::ALL {
        add_unique(&mut symbols, m.symbol());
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
                add_unique(&mut symbols, &magic.get(t.elemental.name()).unwrap_or(&magic["dark"]).symbol);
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

/// Réglages de la bataille, à partir des animations chargées (`anim(symbole)`, None si absent) et de la cadence des planches.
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
    add_spawned(data, &mut names);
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
    // effets : dans un ordre fixe, ceux qui sont chargés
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
    for m in HitMark::ALL {
        add_unique(&mut fx_names, m.symbol());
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
    let mut pools: HashMap<String, HashMap<u32, Vec<String>>> = HashMap::new();
    let mut variants = HashMap::new();
    for (pool, level) in stage
        .portals
        .iter()
        .map(|p| (&p.spawn, p.level))
        .chain(stage.waves.iter().map(|w| (&w.pool, w.level)))
    {
        let Some(list) = data.wave_pools.get(pool).and_then(|p| p.get(&level)) else {
            continue;
        };
        pools.entry(pool.clone()).or_default().insert(level, list.clone());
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
        },
        hero: hero_key,
        slots,
        kinds,
        fx_kinds,
        ammo,
        magic,
        spells,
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

pub(super) const ANIM_NAMES: [&str; 8] = ["standby", "move", "attack", "hit", "dead", "fly", "recover", "hit_stun"];
const STANDBY: usize = 0;
const MOVE: usize = 1;
const ATTACK: usize = 2;
const DEAD: usize = 4;

/// Une sorte d'unité de la bataille : animations, événements d'attaque.
pub(super) fn world_kind(t: &UnitType, a: &AnimInfo, fps: f64) -> Kind {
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
    // animation qui contient une image (parmi `among`) et instant depuis son début
    let place_in = |frame: f64, among: &[usize]| -> Option<(usize, f64)> {
        among.iter().copied().find_map(|k| {
            let r = get(ANIM_NAMES[k])?;
            let at = frame - 1.0 - r.start;
            (at >= 0.0 && at < r.length).then_some((k, at / fps))
        })
    };
    // les événements : pendant l'attaque, le repos ou la mort
    let place = |frame: f64| place_in(frame, &[ATTACK, STANDBY, DEAD]);
    let hit_box = |frame: f64| a.hit_boxes.get((frame - 1.0) as usize).copied().flatten().unwrap_or(a.reach);
    let mut placed: Vec<(usize, AttackEvent)> = Vec::new();
    for h in &t.hits {
        let Some((k, time)) = place(h.frame) else { continue };
        let area = match h.area {
            HitArea::Body => a.body,
            HitArea::Hit => hit_box(h.frame),
        };
        let hit = HitParams {
            max_targets: h.max_targets,
            mult: h.mult,
            effect: h.effect,
            impact: h.stun,
            push: h.knock,
            fatality: h.fatality,
        };
        placed.push((
            k,
            AttackEvent::Hit {
                time,
                hit,
                area,
                fx: h.fx.clone(),
                sounds: h.sounds.clone(),
            },
        ));
    }
    for s in &t.shots {
        let Some((k, time)) = place(s.frame) else { continue };
        let ammo = s.ammo.clone();
        let (dy, speed, speed_rand, aimed) = (s.dy, s.speed, s.speed_rand, s.aimed);
        placed.push((
            k,
            AttackEvent::Shot {
                time,
                ammo,
                dy,
                speed,
                speed_rand,
                aimed,
            },
        ));
    }
    placed.extend(
        t.magic
            .iter()
            .filter_map(|&f| place(f))
            .map(|(k, time)| (k, AttackEvent::Magic { time })),
    );
    for (f, name, volume) in &t.sounds {
        let Some((k, time)) = place(*f) else { continue };
        let (name, volume) = (name.clone(), *volume);
        placed.push((k, AttackEvent::Sound { time, name, volume }));
    }
    for &(f, amount) in &t.heals {
        let Some((k, time)) = place(f) else { continue };
        placed.push((
            k,
            AttackEvent::Heal {
                time,
                amount,
                area: hit_box(f),
            },
        ));
    }
    placed.extend(
        t.dies
            .iter()
            .filter_map(|&f| place(f))
            .map(|(k, time)| (k, AttackEvent::Die { time })),
    );
    let take = |anim: usize| -> Vec<AttackEvent> {
        let mut v: Vec<AttackEvent> = placed.iter().filter(|(k, _)| *k == anim).map(|(_, e)| e.clone()).collect();
        v.sort_by(|x, y| x.time().total_cmp(&y.time()));
        v
    };
    let events = take(ATTACK);
    let spans = |list: &[(f64, f64, f64)], among: &[usize]| -> Vec<Dash> {
        list.iter()
            .filter_map(|&(first, last, speed)| {
                let (anim, from) = place_in(first, among)?;
                Some(Dash {
                    anim,
                    from,
                    to: from + (last - first + 1.0) / fps,
                    speed,
                })
            })
            .collect()
    };
    let dashes = spans(&t.dashes, &[ATTACK, STANDBY, DEAD]);
    let walk = spans(&t.walk, &[MOVE]);
    Kind {
        key: t.key.clone(),
        hp: t.hp,
        attack: t.attack,
        attack_type: t.attack_type,
        speed: t.speed,
        cooldown: t.cooldown,
        resist: t.resist,
        elemental: t.elemental,
        guard: t.guard,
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
        idle_events: take(STANDBY),
        death_events: take(DEAD),
        spawns: t.spawns.as_ref().map(|s| Spawner {
            unit: s.unit.clone(),
            every: s.every.map(|f| f / FLASH_FPS),
            max: s.max,
        }),
        walk,
        dashes,
    }
}

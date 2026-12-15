//! Préparation d'une bataille : symboles à charger pour un niveau, puis réglages de la
//! simulation à partir des animations chargées.

use super::*;

/// Bâtiments invocables par les sorts b_*.
pub(super) const BUILDINGS: [&str; 7] = ["towerarrow", "towerfire", "towerice", "towerthunder", "wall", "altar", "castle"];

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
/// Unités que fait sortir l'emplacement `name` de la formation : son équipe, ou elle-même.
fn members<'a>(data: &'a GameData, name: &'a str) -> Vec<&'a str> {
    match data.units.iter().find(|u| u.name_id == name) {
        Some(row) if !row.team.is_empty() => row.team.iter().map(String::as_str).collect(),
        _ => vec![name],
    }
}

pub(super) fn stage_unit_names(data: &GameData, stage: &StageData, heroes: &[String], formation: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    for h in heroes {
        add_unique(&mut names, h);
    }
    for n in formation.iter().filter(|n| !n.is_empty()) {
        for m in members(data, n) {
            add_unique(&mut names, m);
        }
    }
    for b in [&stage.player_base, &stage.enemy_base].into_iter().flatten() {
        add_unique(&mut names, &b.kind);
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
    heroes: &[String],
    formation: &[String],
    spells: &[String],
) -> Result<(Vec<String>, String), String> {
    let stage = stage_data(data, stage_id)?;
    let mut names = stage_unit_names(data, stage, heroes, formation);
    for sp in spells {
        if let Some(b) = data.spells.get(sp).and_then(|s| s.building.as_deref()) {
            add_unique(&mut names, b);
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
    for n in &names {
        let Ok(t) = unit_type_from(data, n, None) else { continue };
        add_unique(&mut symbols, &t.symbol);
        if let Some(list) = data.blood.get(&t.blood) {
            for b in list {
                add_unique(&mut symbols, b);
            }
        }
        for p in data.body_parts_of(&t.name_id) {
            add_unique(&mut symbols, &p);
        }
        for shot in &t.shots {
            let a = &data.ammo[ammo_of(&data.ammo, &shot.ammo)];
            add_unique(&mut symbols, &a.symbol);
            // projectiles lancés à l'éclatement (aiguilles de la boule à pointes)
            if let Some(b) = &a.burst {
                add_unique(&mut symbols, &data.ammo[ammo_of(&data.ammo, &b.ammo)].symbol);
            }
        }
        if !t.magic.is_empty() {
            // une unité du joueur peut recevoir un élément de son objet : toutes les magies
            if heroes.contains(n) || formation.contains(n) {
                for m in data.magic.values() {
                    add_unique(&mut symbols, &m.symbol);
                }
            } else if let Some(m) = magic_of(&data.magic, t.elemental) {
                add_unique(&mut symbols, &data.magic[m].symbol);
            }
        }
    }
    for sp in spells {
        if let Some(s) = data.spells.get(sp).filter(|s| !s.symbol.is_empty()) {
            add_unique(&mut symbols, &s.symbol);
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

/// Projectile de ce nom, sinon la flèche.
pub(super) fn ammo_of(ammo: &Table<AmmoDef>, name: &str) -> usize {
    ammo.index(name).or_else(|| ammo.index("ARROW")).unwrap_or(0)
}

/// Magie d'un élément, sinon celle des ténèbres.
pub(super) fn magic_of(magic: &Table<MagicDef>, element: Element) -> Option<usize> {
    magic.index(element.name()).or_else(|| magic.index("dark"))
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
    /// les héros (3 au plus) ; l'emplacement n° s de la formation appartient au héros s / 2
    pub heroes: &'a [String],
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
    let mut names = stage_unit_names(data, &stage, party.heroes, party.formation);
    for b in BUILDINGS {
        add_unique(&mut names, b);
    }
    add_spawned(data, &mut names);
    let mut types: Vec<UnitType> = names.iter().filter_map(|n| unit_type_from(data, n, None).ok()).collect();
    let mut player = Vec::new();
    for h in party.heroes {
        add_unique(&mut player, h);
    }
    for n in party.formation {
        add_unique(&mut player, n);
    }
    for n in &player {
        // les membres d'une équipe reçoivent les compétences et l'objet de l'équipe
        let bonus = (party.bonus)(n).unwrap_or_default();
        for m in members(data, n) {
            if let Ok(t) = unit_type_from(data, m, Some(&bonus)) {
                types.push(t);
            }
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
        kinds.push(world_kind(data, &t, &a, fps));
        available.push(t);
    }
    let mut heroes = Vec::new();
    for h in party.heroes {
        let key = format!("+{h}");
        if !available.iter().any(|t| t.key == key) {
            return Err(format!("Héros non chargé : {h}"));
        }
        heroes.push(key);
    }
    if heroes.is_empty() {
        return Err("Aucun héros".to_string());
    }
    let slots = party
        .formation
        .iter()
        .take(6)
        .enumerate()
        .filter_map(|(n, name)| {
            // emplacement vide : il garde sa place (2 par héros) mais ne fait rien sortir
            if name.is_empty() {
                return Some(Slot {
                    kinds: Vec::new(),
                    group: 10 + n as u8,
                    pop: 0.0,
                    spawn_delay: 0.0,
                });
            }
            let kinds: Vec<usize> = members(data, name)
                .iter()
                .filter_map(|m| available.iter().position(|t| t.key == format!("+{m}")))
                .collect();
            let first = *kinds.first()?;
            // une équipe : sa population et son délai, ceux de sa propre ligne
            let (pop, spawn_delay) = match data.units.iter().find(|u| u.name_id == *name) {
                Some(row) if !row.team.is_empty() => {
                    let bonus = (party.bonus)(name).unwrap_or_default();
                    (total_stats(data, row, Some(&bonus)).pop, row.wait_spawn)
                }
                _ => (available[first].pop, available[first].spawn_delay),
            };
            Some(Slot {
                kinds,
                group: 10 + n as u8,
                pop,
                spawn_delay,
            })
        })
        .collect();
    // effets : dans l'ordre des tables, ceux qui sont chargés
    let mut fx_names = Vec::new();
    for a in data.ammo.values() {
        add_unique(&mut fx_names, &a.symbol);
    }
    for m in data.magic.values() {
        add_unique(&mut fx_names, &m.symbol);
    }
    for s in data.spells.values().filter(|s| !s.symbol.is_empty()) {
        add_unique(&mut fx_names, &s.symbol);
    }
    for m in HitMark::ALL {
        add_unique(&mut fx_names, m.symbol());
    }
    for list in data.blood.values() {
        for b in list {
            add_unique(&mut fx_names, b);
        }
    }
    for n in data.body_parts.keys() {
        for p in data.body_parts_of(n) {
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
        rules: {
            // le rythme lent ne vaut que pour les niveaux à bases
            let mut r = data.rules.clone();
            if stage.player_base.is_none() || stage.enemy_base.is_none() {
                r.pace = 0.0;
            }
            r
        },
        heroes,
        slots,
        kinds,
        fx_kinds,
        ammo: data.ammo.clone(),
        magic: data.magic.clone(),
        spells: data.spells.clone(),
        blood: data.blood.clone(),
        stage: Stage {
            units: stage.units.clone(),
            portals: stage.portals.clone(),
            waves: stage.waves.clone(),
            player_base: stage.player_base.clone(),
            enemy_base: stage.enemy_base.clone(),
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
pub(super) fn world_kind(data: &GameData, t: &UnitType, a: &AnimInfo, fps: f64) -> Kind {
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
        placed.push((
            k,
            AttackEvent::Hit {
                time,
                hit: h.hit,
                area,
                fx: h.fx.clone(),
                sounds: h.sounds.clone(),
            },
        ));
    }
    for s in &t.shots {
        let Some((k, time)) = place(s.frame) else { continue };
        let ammo = ammo_of(&data.ammo, &s.ammo);
        let (dx, dy, speed, speed_rand, aimed, lift) = (s.dx, s.dy, s.speed, s.speed_rand, s.aimed, s.lift);
        placed.push((
            k,
            AttackEvent::Shot {
                time,
                ammo,
                dx,
                dy,
                speed,
                speed_rand,
                aimed,
                lift,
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
        blood: data.blood.index(&t.blood),
        size: t.size,
        magic: if t.magic.is_empty() {
            None
        } else {
            magic_of(&data.magic, t.elemental)
        },
        body_parts: data.body_parts_of(&t.name_id),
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
        cave: t.cave,
        walk,
        dashes,
    }
}

//! Le niveau : départ de la bataille, unités placées, portails et vagues, ordres du joueur
//! (drapeaux, sorts, constructions), pas de simulation, et ce que le jeu lit de la bataille.

use super::*;

/// Options de création d'une unité (`Battle::spawn`).
#[derive(Default)]
pub(super) struct SpawnOpts {
    pub(super) group: Option<f64>,
    pub(super) post: Option<f64>,
    pub(super) hp: Option<f64>,
    pub(super) attack: Option<f64>,
    pub(super) scale: Option<f64>,
    pub(super) role: Option<Role>,
    pub(super) y: Option<f64>,
}

pub(super) struct Wave {
    pub(super) pool: String,
    pub(super) level: u32,
    pub(super) delay: f64,
    pub(super) timer: f64,
}

pub(super) struct Portal {
    pub(super) spawn: String,
    pub(super) level: u32,
    pub(super) group: u8,
    /// grotte (`portalcave`) : ses unités sortent par son entrée (règle `CAVE_EXIT`)
    pub(super) cave: bool,
}

/// Entrée d'une grotte, par rapport à son x : centre de l'ouverture et demi-largeur où les
/// unités apparaissent.
pub const CAVE_MOUTH: (f64, f64) = (3.0, 12.0);
/// Postes des unités sorties d'une grotte : de 20 à 100 unités devant son entrée.
pub(super) const CAVE_POSTS: (f64, f64) = (20.0, 80.0);
/// Groupe des unités sorties d'un château.
const SPAWN_GROUP: u8 = 82;

impl Battle {
    /// Remet la bataille au départ.
    pub fn reset(&mut self) {
        self.random.seed(self.seed);
        self.clear();
        self.steps = 0;
        self.commands.clear();
        self.time = 0.0;
        self.result = None;
        self.mana = 0.0;
        self.mana_timer = 0.0;
        let start = self.setup.rules.start_flag;
        self.boss.clear();
        self.portals.clear();
        self.bases = [None, None];
        let n = self.setup.heroes.len();
        self.hero_flag = vec![start; n];
        self.hero_timer = vec![0.0; n];
        self.hero_deaths = vec![0; n];
        self.heroes = vec![None; n];
        for h in 0..n {
            self.heroes[h] = self.spawn_hero(h);
        }
        // les bases : structures au bout de chaque camp
        for (team, base) in [self.setup.stage.player_base.clone(), self.setup.stage.enemy_base.clone()].into_iter().enumerate() {
            let Some(b) = base else { continue };
            self.bases[team] = self.spawn_known(
                &b.kind,
                team as u8,
                b.x,
                SpawnOpts {
                    group: Some(f64::from(BASE_GROUPS[team])),
                    hp: b.hp,
                    role: Some(Role::Structure),
                    y: Some(-LANE_DEPTH * 0.5),
                    ..Default::default()
                },
            );
        }
        for s in 0..self.setup.slots.len() {
            self.slot_flag[s] = start;
            self.slot_timer[s] = 0.0;
        }
        for u in self.setup.stage.units.clone() {
            let boss = u.role == "boss";
            let i = self.spawn_known(
                &u.unit,
                1,
                u.x,
                SpawnOpts {
                    group: u.group,
                    hp: u.hp,
                    attack: u.attack,
                    scale: u.scale,
                    role: if boss { Some(Role::Boss) } else { None },
                    ..Default::default()
                },
            );
            if let (Some(i), true) = (i, boss) {
                self.boss.push(i);
            }
        }
        for p in self.setup.stage.portals.clone() {
            let y = -LANE_DEPTH - self.random.next_f64() * 5.0;
            let i = self.spawn_known(
                &p.kind,
                1,
                p.x,
                SpawnOpts {
                    group: p.group,
                    hp: p.hp,
                    y: Some(y),
                    ..Default::default()
                },
            );
            if let Some(i) = i {
                self.portals.insert(
                    i,
                    Portal {
                        cave: self.setup.kinds[self.u.kind[i] as usize].cave,
                        spawn: p.spawn,
                        level: p.level,
                        group: p.group.unwrap_or(0.0) as u8,
                    },
                );
            }
        }
        self.waves = self
            .setup
            .stage
            .waves
            .iter()
            .map(|w| Wave {
                pool: w.pool.clone(),
                level: w.level,
                delay: w.delay,
                timer: w.delay * 1.5,
            })
            .collect();
    }

    /// Avec des bases, la bataille se joue sur elles ; sans, c'est l'ancien niveau (boss et héros).
    pub(super) fn with_bases(&self) -> bool {
        self.setup.stage.enemy_base.is_some() && self.setup.stage.player_base.is_some()
    }

    /// Le héros n° h apparaît (au départ ou à son retour) : près de sa base, ou hors du terrain.
    fn spawn_hero(&mut self, h: usize) -> Option<usize> {
        let key = self.setup.heroes.get(h)?.clone();
        let x = self.setup.stage.player_base.as_ref().map_or(-100.0, |b| b.x + 30.0);
        let post = self.hero_flag[h];
        self.spawn_known(
            &key,
            0,
            x,
            SpawnOpts {
                group: Some(f64::from(hero_group(h))),
                post: Some(post),
                role: Some(Role::Hero),
                ..Default::default()
            },
        )
    }

    /// Le héros n° h, s'il est en vie.
    pub(super) fn hero_unit(&self, h: usize) -> Option<usize> {
        self.heroes.get(h).copied().flatten().filter(|&i| self.is_alive_unit(i))
    }

    /// Le héros dont dépend l'emplacement s (deux emplacements par héros).
    pub(super) fn slot_hero(&self, s: usize) -> usize {
        (s / 2).min(self.setup.heroes.len().saturating_sub(1))
    }

    /// Le héros de ce corps, si c'en est un.
    fn hero_index(&self, i: usize) -> Option<usize> {
        self.heroes.iter().position(|&x| x == Some(i))
    }

    pub(super) fn spawn_known(&mut self, name: &str, team: u8, x: f64, opts: SpawnOpts) -> Option<usize> {
        let &kind = self.kind_index.get(name)?;
        let y = match opts.y {
            Some(y) => y,
            None => -self.random.next_f64() * LANE_DEPTH,
        };
        Some(self.spawn(kind, team, x, y, &opts))
    }

    /// Une unité tirée de la réserve ; son numéro, si la réserve en a une.
    pub(super) fn spawn_from_pool(&mut self, pool: &str, level: u32, x: f64, group: u8, post: f64) -> Option<usize> {
        let list = match self.setup.pools.get(pool).and_then(|p| p.get(&level)) {
            Some(l) if !l.is_empty() => l.clone(),
            _ => return None,
        };
        let pick = list[(self.random.next_f64() * list.len() as f64).floor() as usize].clone();
        let v = self.setup.variants.get(&pick).cloned();
        let name = v.as_ref().map_or(pick.clone(), |v| v.unit.clone());
        self.spawn_known(
            &name,
            1,
            x,
            SpawnOpts {
                group: Some(group as f64),
                post: Some(post),
                hp: v.as_ref().and_then(|v| v.hp),
                attack: v.as_ref().and_then(|v| v.attack),
                scale: v.as_ref().and_then(|v| v.scale),
                ..Default::default()
            },
        )
    }

    /// ZBuildPortal.spamUnit (onStructureAction).
    pub(super) fn portal_action(&mut self, i: usize) {
        if self.result.is_some() {
            return;
        }
        let Some(p) = self.portals.get(&i) else { return };
        let (spawn, level, group, cave) = (p.spawn.clone(), p.level, p.group, p.cave);
        let max = self.setup.rules.portal_max;
        // ses unités en vie (le portail compte dans son groupe)
        let count = usize::try_from(self.group_count[group as usize] - 1).unwrap_or(0);
        if count < max {
            if cave {
                // par l'entrée, puis vers un poste devant la grotte (côté joueur)
                let mouth = self.u.x[i] as f64 + CAVE_MOUTH.0;
                let x = mouth + (self.random.next_f64() * 2.0 - 1.0) * CAVE_MOUTH.1;
                let post = mouth - CAVE_POSTS.0 - self.random.next_f64() * CAVE_POSTS.1;
                if let Some(n) = self.spawn_from_pool(&spawn, level, x, group, post) {
                    self.events.push(Event::Emerge(n));
                }
            } else {
                let x = self.u.x[i] as f64 - 50.0 + self.random.next_f64() * 100.0;
                self.spawn_from_pool(&spawn, level, x, group, x);
            }
        }
        if count * 2 >= max {
            self.command_group(1, group, 100.0);
        }
    }

    /// spamUnit : un bâtiment (le château) fait sortir ses unités tout au long de la bataille ; elles
    /// vont se poster devant lui.
    pub(super) fn structure_spawn(&mut self, i: usize, kind: usize) {
        let Some(s) = &self.setup.kinds[kind].spawns else { return };
        self.u.t_spawn[i] = (self.u.t_spawn[i] as f64 - DT) as f32;
        if self.u.t_spawn[i] > 0.0 || self.result.is_some() {
            return;
        }
        let (unit, every, max) = (s.unit.clone(), s.every, s.max);
        self.u.t_spawn[i] = (every[0] + self.random.next_f64() * (every[1] - every[0])) as f32;
        let team = self.u.team[i];
        let out = (0..self.high)
            .filter(|&j| self.is_alive_unit(j) && self.u.team[j] == team && self.u.group[j] == SPAWN_GROUP)
            .count();
        if out >= max {
            return;
        }
        let x0 = self.u.x[i] as f64;
        let x = x0 - 50.0 + self.random.next_f64() * 100.0;
        let ahead = if team == 0 { 1.0 } else { -1.0 };
        let post = x0 + ahead * (100.0 + self.random.next_f64() * 100.0);
        let opts = SpawnOpts {
            group: Some(f64::from(SPAWN_GROUP)),
            post: Some(post),
            ..Default::default()
        };
        self.spawn_known(&unit, team, x, opts);
    }

    /// Drapeau du héros ou d'un groupe de la formation.
    pub fn set_flag(&mut self, squad: Squad, x: f64) {
        self.commands.push(Command::Flag {
            step: self.steps,
            slot: squad,
            x,
        });
        let x = x.min(self.setup.length).max(0.0);
        match squad {
            Squad::Hero(h) if h < self.heroes.len() => {
                self.hero_flag[h] = x;
                self.command_group(0, hero_group(h), x);
            }
            Squad::Hero(_) => {}
            Squad::Slot(s) if s < self.setup.slots.len() => {
                self.slot_flag[s] = x;
                let g = self.setup.slots[s].group;
                self.command_group(0, g, x);
            }
            Squad::Slot(_) => {}
        }
    }

    /// Lance un sort du joueur s'il reste assez de mana, et le paie.
    pub fn cast_spell(&mut self, name: &str, x: f64, cost: f64) -> bool {
        self.commands.push(Command::Spell {
            step: self.steps,
            name: name.to_string(),
            x,
            cost,
        });
        if self.result.is_some() || self.setup.spells.index(name).is_none() || self.mana < cost {
            return false;
        }
        let x = x.min(self.setup.length).max(0.0);
        if !self.fx_cast(name, x, 0) {
            return false;
        }
        self.mana -= cost;
        true
    }

    /// Applique un ordre enregistré.
    pub fn apply(&mut self, c: &Command) {
        match c {
            Command::Flag { slot, x, .. } => self.set_flag(*slot, *x),
            Command::Spell { name, x, cost, .. } => {
                self.cast_spell(name, *x, *cost);
            }
        }
    }

    /// Rejoue depuis le début jusqu'au pas n° `steps` avec ces ordres.
    pub fn replay(&mut self, commands: &[Command], steps: u64) {
        self.reset();
        let mut c = 0;
        while self.steps < steps {
            while c < commands.len() && commands[c].step() <= self.steps {
                self.apply(&commands[c]);
                c += 1;
            }
            self.step();
        }
        while c < commands.len() && commands[c].step() <= self.steps {
            self.apply(&commands[c]);
            c += 1;
        }
    }

    /// Sort de construction (onBuild).
    pub(super) fn build(&mut self, name: &str, x: f64) -> bool {
        let g = BUILD_GROUP;
        let n = (0..self.high)
            .filter(|&i| self.u.alive[i] != 0 && self.u.team[i] == 0 && self.u.group[i] == g && self.u.state[i] != State::Dead)
            .count();
        if n >= self.setup.rules.max_buildings {
            return false;
        }
        let y = -LANE_DEPTH - self.random.next_f64() * 5.0;
        self.spawn_known(
            name,
            0,
            x,
            SpawnOpts {
                group: Some(g as f64),
                y: Some(y),
                ..Default::default()
            },
        )
        .is_some()
    }

    /// onDeath.
    pub(super) fn on_death(&mut self, i: usize) {
        if self.result.is_some() {
            return;
        }
        if self.with_bases() {
            if Some(i) == self.bases[1] {
                self.result = Some(Outcome::Win);
            } else if Some(i) == self.bases[0] {
                self.result = Some(Outcome::Lose);
            } else if let Some(h) = self.hero_index(i) {
                // un héros mort revient seul : plus longtemps à chaque mort
                self.hero_deaths[h] += 1;
                let base = nonzero_or(Some(self.setup.rules.hero_respawn), 200.0) / 24.0;
                let growth = nonzero_or(Some(self.setup.rules.hero_respawn_growth), 1.5);
                self.hero_timer[h] = base * growth.powi(self.hero_deaths[h] as i32 - 1);
            }
        } else if self.heroes.first().copied().flatten() == Some(i) {
            self.result = Some(Outcome::Lose);
        } else if let Some(p) = self.boss.iter().position(|&b| b == i) {
            self.boss.remove(p);
            if self.boss.is_empty() {
                self.result = Some(Outcome::Win);
            }
        }
    }

    /// Un pas de simulation.
    pub fn step(&mut self) {
        self.steps += 1;
        if self.result.is_none() {
            self.time += DT;
            self.mana_timer += DT;
            while self.mana_timer >= 24.0 / FLASH_FPS {
                self.mana_timer -= 24.0 / FLASH_FPS;
                self.mana = self.setup.rules.mana_max.min(self.mana + 1.0);
            }
            if self.with_bases() {
                for h in 0..self.heroes.len() {
                    let Some(i) = self.heroes[h] else { continue };
                    if self.u.state[i] != State::Dead {
                        continue;
                    }
                    self.hero_timer[h] -= DT;
                    if self.hero_timer[h] <= 0.0 {
                        self.remove(i);
                        self.heroes[h] = self.spawn_hero(h);
                    }
                }
            }
            for s in 0..self.setup.slots.len() {
                let slot = self.setup.slots[s].clone();
                if self.group_count[slot.group as usize] as f64 >= slot.pop {
                    continue;
                }
                // sans son héros, un emplacement ne fait rien sortir
                if self.with_bases() && self.hero_unit(self.slot_hero(s)).is_none() {
                    continue;
                }
                self.slot_timer[s] -= DT;
                if self.slot_timer[s] > 0.0 {
                    continue;
                }
                self.slot_timer[s] = slot.spawn_delay * 24.0 / FLASH_FPS;
                // équipe : le membre le moins présent sur le terrain (le premier à égalité)
                let kind = if slot.kinds.len() == 1 {
                    slot.kinds[0]
                } else {
                    let alive = |k: usize| {
                        (0..self.high)
                            .filter(|&i| {
                                self.u.alive[i] != 0
                                    && self.u.group[i] == slot.group
                                    && self.u.kind[i] as usize == k
                                    && self.u.state[i] != State::Dead
                            })
                            .count()
                    };
                    *slot.kinds.iter().min_by_key(|&&k| alive(k)).expect("équipe non vide")
                };
                let y = -self.random.next_f64() * LANE_DEPTH;
                let post = self.slot_flag[s] - 50.0 + self.random.next_f64() * 100.0;
                let from = self.setup.stage.player_base.as_ref().map_or(-100.0, |b| b.x + 30.0);
                self.spawn(
                    kind,
                    0,
                    from,
                    y,
                    &SpawnOpts {
                        group: Some(slot.group as f64),
                        post: Some(post),
                        ..Default::default()
                    },
                );
            }
            let wave_group = WAVE_GROUP;
            for w in 0..self.waves.len() {
                if self.group_count[wave_group as usize] >= self.setup.rules.wave_max as i32 {
                    continue;
                }
                self.waves[w].timer -= DT;
                if self.waves[w].timer > 0.0 {
                    continue;
                }
                self.waves[w].timer = self.waves[w].delay + self.random.next_f64() * 50.0 / FLASH_FPS;
                let (pool, level) = (self.waves[w].pool.clone(), self.waves[w].level);
                let from = self.setup.stage.enemy_base.as_ref().map_or(self.setup.length + 100.0, |b| b.x - 30.0);
                let x = from + self.random.next_f64() * 100.0;
                let post = self.random.next_f64() * 100.0 - 50.0;
                self.spawn_from_pool(&pool, level, x, wave_group, post);
            }
        }
        self.world_step();
        let first_dead = self.heroes.first().copied().flatten().is_some_and(|h| self.u.state[h] == State::Dead);
        if !self.with_bases() && first_dead && self.result.is_none() {
            self.result = Some(Outcome::Lose);
        }
    }

    /// Sons et textes émis depuis le dernier appel.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub(super) fn sound(&mut self, name: &str, volume: f64, x: f64) {
        self.events.push(Event::Sound(name.to_string(), volume, x));
    }

    /// Sons joués ensemble en x.
    pub(super) fn play(&mut self, sounds: &Sounds, x: f64) {
        for s in sounds {
            self.sound(&s.name, s.volume, x);
        }
    }

    /// setHitDamageText : texte au-dessus de l'unité e.
    pub(super) fn say(&mut self, e: usize, text: String, style: f64) {
        let b = self.kind_of(e).body;
        let y = self.u.y[e] as f64 + self.u.lift[e] as f64 - (b[3] - b[1]) * self.u.scale[e] as f64;
        self.events.push(Event::Text(text, style, self.u.x[e] as f64, y));
    }

    /// Unités (de 0 à `high()`), en lecture.
    pub fn units(&self) -> &Units {
        &self.u
    }
    /// Effets (de 0 à `fx_count()`), en lecture.
    pub fn effects(&self) -> &Effects {
        &self.fx
    }
    pub fn high(&self) -> usize {
        self.high
    }
    pub fn fx_count(&self) -> usize {
        self.fx_count
    }
    /// Change à chaque apparition (le rendu retrie alors la profondeur).
    pub fn spawn_version(&self) -> u32 {
        self.spawn_version
    }
    pub fn kills(&self) -> [u32; 2] {
        self.kills
    }
    /// Vie du héros, de 0 à 1 (heroHp) : le premier héros.
    pub fn hero_hp(&self) -> f64 {
        self.hero_hp_of(0)
    }
    /// Vie du héros n° h, de 0 à 1 (0 : mort ou pas encore revenu).
    pub fn hero_hp_of(&self, h: usize) -> f64 {
        self.hero_unit(h).map_or(0.0, |i| f64::from(self.u.hp[i]) / f64::from(self.u.max_hp[i]))
    }
    /// Nombre de héros.
    pub fn hero_count(&self) -> usize {
        self.heroes.len()
    }
    /// Le héros n° h, mort : part (0 à 1) du temps de retour écoulée ; None s'il est en vie.
    pub fn hero_respawn(&self, h: usize) -> Option<f64> {
        let i = self.heroes.get(h).copied().flatten()?;
        if self.u.state[i] != State::Dead {
            return None;
        }
        let base = nonzero_or(Some(self.setup.rules.hero_respawn), 200.0) / 24.0;
        let growth = nonzero_or(Some(self.setup.rules.hero_respawn_growth), 1.5);
        let total = base * growth.powi(self.hero_deaths[h] as i32 - 1);
        Some((1.0 - self.hero_timer[h] / total).clamp(0.0, 1.0))
    }
    /// PV d'une base (0 joueur, 1 ennemie) : (points, maximum), si le niveau en a une.
    pub fn base_hp(&self, team: usize) -> Option<(f64, f64)> {
        let i = self.bases.get(team).copied().flatten()?;
        Some((f64::from(self.u.hp[i]).max(0.0), f64::from(self.u.max_hp[i])))
    }
    /// Temps (s) avant le prochain renfort du groupe n.
    pub fn slot_timer(&self, n: usize) -> f64 {
        self.slot_timer[n]
    }
    /// Numéro de l'unité du premier héros (aucune avant le départ).
    pub fn hero(&self) -> Option<usize> {
        self.heroes.first().copied().flatten()
    }
    /// Numéro de l'unité du héros n° h (son corps s'il est mort).
    pub fn hero_of(&self, h: usize) -> Option<usize> {
        self.heroes.get(h).copied().flatten()
    }
    pub fn setup(&self) -> &Setup {
        &self.setup
    }
    /// Effectif vivant de chaque groupe (barre de bataille).
    pub fn group_count(&self, group: u8) -> i32 {
        self.group_count[group as usize]
    }
    /// Teinte d'état à afficher (brûlure, poison, gel, foudre, rage,
    /// bouclier, régénération), ajout RVB sur 255.
    pub fn tint(&self, i: usize) -> Option<[u32; 3]> {
        let u = &self.u;
        if u.t_burn[i] > 0.0 {
            Some([120, 30, 0])
        } else if u.t_poison[i] > 0.0 {
            Some([30, 0, 120])
        } else if u.t_freeze[i] > 0.0 {
            Some([0, 60, 180])
        } else if u.t_shock[i] > 0.0 {
            Some([90, 180, 30])
        } else if u.t_rage[i] > 0.0 {
            Some([30, 0, 0])
        } else if u.t_shield[i] > 0.0 {
            Some([30, 30, 10])
        } else if u.t_regen[i] > 0.0 {
            Some([0, 30, 0])
        } else {
            None
        }
    }
    /// Zone touchée par un sort autour du point visé : (x0, x1, allié).
    pub fn spell_area(&self, name: &str) -> Option<(f64, f64, bool)> {
        let s = self.setup.spells.get(name)?;
        if matches!(s.kind, SpellKind::Firstaid | SpellKind::Build) {
            return None;
        }
        let ally = s.kind.on_allies();
        if s.kind == SpellKind::Arrows {
            return Some((-50.0, 50.0, ally));
        }
        let k = self.setup.fx_kinds.get(*self.fx_index.get(&s.symbol)?)?;
        let (mut b0, mut b1) = (f64::INFINITY, f64::NEG_INFINITY);
        for &f in &s.frames {
            let i = f as usize;
            let area = i
                .checked_sub(1)
                .and_then(|j| k.hit_boxes.get(j).copied().flatten())
                .or_else(|| k.hit_boxes.get(i).copied().flatten())
                .or(k.reach);
            if let Some(a) = area {
                b0 = b0.min(a[0]);
                b1 = b1.max(a[2]);
            }
        }
        if b0 > b1 {
            return None;
        }
        if s.kind == SpellKind::Meteor {
            return Some((b0 - 50.0, b1 + 50.0, ally));
        }
        let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &s.parts {
            x0 = x0.min(p.dx + b0 * p.scale);
            x1 = x1.max(p.dx + b1 * p.scale);
        }
        Some((x0, x1, ally))
    }

    /// Unités vivantes.
    pub fn alive(&self) -> u32 {
        self.alive_count
    }
}

//! La bataille : portage de `world.ts` (unités), `effects.ts` (projectiles, magies, sorts,
//! impacts, sang) et `stage.ts` (règles du niveau), au bit près.
//!
//! En TypeScript ce sont trois objets qui s'appellent les uns les autres (World ↔ Effects,
//! World → StageBattle par des rappels) ; ici une seule structure `Battle` les regroupe, avec
//! les tableaux des unités dans `u` et ceux des effets dans `fx`. Les opérations et les tirages
//! au hasard se font dans le même ordre, et les valeurs rangées dans des Float32Array en
//! TypeScript sont des `f32` ici (calcul en `f64`, puis arrondi au rangement, comme JavaScript).

use std::collections::HashMap;

use crate::random::{fingerprint, Random};
use crate::setup::{js_key, AttackEvent, Box4, Command, FxKind, HitParams, Kind, Setup};
use crate::simmath::{atan2, cos, sin, DRAG_30, DRAG_98};

pub const FLASH_FPS: f64 = 22.0;
/// Pas de simulation fixe.
pub const DT: f64 = 1.0 / 30.0;
/// Images Flash par pas de simulation.
pub const FF: f64 = FLASH_FPS / 30.0;
const LANE_DEPTH: f64 = 20.0;
const FADE_TIME: f64 = 1.0;
const AI_DELAY: f64 = 12.0 / FLASH_FPS;
const SIGHT: f64 = 100.0;
const BUFF_TIME: f64 = 30.0 * 24.0;
const DOT_TIME: f64 = 20.0 * 24.0;
const STUN_TIME: f64 = 5.0 * 24.0;
const DOT_PERIOD: f64 = 60.0;
const MAX_DECALS: u32 = 400;
const PART_FLOOR: f64 = 230.0;

// États (State) et animations (Anim) de world.ts
pub const MOVE: u8 = 0;
pub const IDLE: u8 = 1;
pub const ATTACK: u8 = 2;
pub const HIT: u8 = 3;
pub const DEAD: u8 = 4;
pub const FLY: u8 = 5;
const A_STANDBY: u8 = 0;
const A_MOVE: u8 = 1;
const A_ATTACK: u8 = 2;
const A_HIT: u8 = 3;
const A_DEAD: u8 = 4;
const A_FLY: u8 = 5;
const A_RECOVER: u8 = 6;
const A_HIT_STUN: u8 = 7;
// Rôles (Role)
pub const R_UNIT: u8 = 0;
pub const R_HERO: u8 = 1;
pub const R_BOSS: u8 = 2;
pub const R_STRUCTURE: u8 = 3;
// Modes des effets (Mode de effects.ts)
pub const M_PROJECTILE: u8 = 0;
pub const M_BOMB: u8 = 1;
pub const M_ANIM: u8 = 2;
pub const M_METEOR: u8 = 3;
pub const M_TORNADO: u8 = 4;
pub const M_RAIN: u8 = 5;
pub const M_VISUAL: u8 = 6;
pub const M_DECAL: u8 = 7;
pub const M_PART: u8 = 8;

/// `a || b` de JavaScript pour un nombre facultatif : b si a est absent, 0 ou NaN.
fn or_js(a: Option<f64>, b: f64) -> f64 {
    match a {
        Some(v) if v != 0.0 && !v.is_nan() => v,
        _ => b,
    }
}

/// `Math.sign(x) || d` de JavaScript.
fn sign_or(x: f64, d: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        d
    }
}

/// getResistanceMult.
fn resist_mult(r: f64) -> f64 {
    if r >= 1.0 {
        0.5
    } else if r == -1.0 {
        -0.5
    } else if r <= -2.0 {
        -1.0
    } else {
        0.0
    }
}

/// Tableaux des unités (world.ts) : un tableau par propriété, de taille `capacity`.
/// Tableaux des unités, en lecture pour le rendu (`Battle::units`).
#[derive(Default)]
pub struct Units {
    pub alive: Vec<u8>,
    pub team: Vec<u8>,
    pub kind: Vec<u8>,
    pub state: Vec<u8>,
    pub anim: Vec<u8>,
    pub group: Vec<u8>,
    pub role: Vec<u8>,
    pub dir: Vec<i8>,
    pub next_event: Vec<u8>,
    pub x: Vec<f32>,
    pub prev_x: Vec<f32>,
    pub y: Vec<f32>,
    pub lift: Vec<f32>,
    pub prev_lift: Vec<f32>,
    pub lift_v: Vec<f32>,
    pub vx: Vec<f32>,
    pub hp: Vec<f32>,
    pub max_hp: Vec<f32>,
    pub atk: Vec<f32>,
    pub scale: Vec<f32>,
    pub speed: Vec<f32>,
    pub post: Vec<f32>,
    pub move_to: Vec<f32>,
    pub action_timer: Vec<f32>,
    pub anim_time: Vec<f32>,
    pub t_rage: Vec<f32>,
    pub t_shield: Vec<f32>,
    pub t_regen: Vec<f32>,
    pub t_recover: Vec<f32>,
    pub t_regen2: Vec<f32>,
    pub t_burn: Vec<f32>,
    pub t_poison: Vec<f32>,
    pub t_freeze: Vec<f32>,
    pub t_shock: Vec<f32>,
    pub burn_dmg: Vec<f32>,
    pub poison_dmg: Vec<f32>,
    pub fresh: Vec<u8>,
}

/// Ce qui définit un effet (le `def` de effects.ts).
#[derive(Clone)]
pub enum Def {
    None,
    Ammo(String),
    Magic(String),
    Spell(String),
}

/// Tableaux des effets (effects.ts), de taille `capacity`.
/// Tableaux des effets, en lecture pour le rendu (`Battle::effects`).
#[derive(Default)]
pub struct Effects {
    pub kind: Vec<u16>,
    pub mode: Vec<u8>,
    pub team: Vec<u8>,
    pub owner: Vec<i32>,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub prev_x: Vec<f32>,
    pub prev_y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub rot: Vec<f32>,
    pub scale: Vec<f32>,
    pub flip: Vec<i8>,
    pub frame: Vec<f32>,
    pub life: Vec<f32>,
    pub atk: Vec<f32>,
    pub atk_b: Vec<f32>,
    pub fixed: Vec<u8>,
    pub gore: Vec<u8>,
    pub attack_type: Vec<String>,
    pub elemental: Vec<String>,
    pub def: Vec<Def>,
}

/// Paramètres de dégâts d'un effet (`Source` de effects.ts).
struct Source {
    team: u8,
    owner: i32,
    atk: f64,
    atk_b: f64,
    attack_type: String,
    elemental: String,
    fixed: bool,
}

impl Source {
    fn fixed(team: u8, atk: f64, elemental: &str) -> Self {
        Self {
            team,
            owner: -1,
            atk,
            atk_b: 0.0,
            attack_type: String::new(),
            elemental: elemental.to_string(),
            fixed: true,
        }
    }
}

/// Options de `World.spawn`.
#[derive(Default)]
struct SpawnOpts {
    group: Option<f64>,
    post: Option<f64>,
    hp: Option<f64>,
    attack: Option<f64>,
    scale: Option<f64>,
    role: Option<u8>,
    y: Option<f64>,
}

struct Wave {
    pool: String,
    level: f64,
    delay: f64,
    timer: f64,
}

struct Portal {
    spawn: String,
    level: f64,
    group: u8,
}

/// Événement émis pendant un pas, pour le jeu (onSound et onText de world.ts) : son à jouer,
/// ou texte au-dessus d'une unité (dégâts, soins, états). Sans effet sur la simulation.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// nom du son, volume, position x
    Sound(String, f64, f64),
    /// texte, style (0 dégâts, 1 brûlure, 2 soin, 3 poison, 4 gel, 5 foudre), position x, y
    Text(String, f64, f64, f64),
}

/// Nombre écrit comme en JavaScript (`${n}`) pour les nombres entiers des textes.
fn js_num(v: f64) -> String {
    if v.is_nan() {
        "NaN".to_string()
    } else if v == 0.0 {
        "0".to_string()
    } else if v.fract() == 0.0 && v.abs() < 1e21 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Résultat de la bataille.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win,
    Lose,
}

pub struct Battle {
    setup: Setup,
    pub seed: u32,
    pub random: Random,
    pub steps: u64,
    pub time: f64,
    pub mana: f64,
    mana_timer: f64,
    pub result: Option<Outcome>,
    hero: i32,
    hero_flag: f64,
    slot_flag: Vec<f64>,
    slot_timer: Vec<f64>,
    waves: Vec<Wave>,
    portals: HashMap<usize, Portal>,
    /// boss vivants, dans l'ordre d'apparition (Set de JavaScript)
    boss: Vec<usize>,
    /// ordres reçus depuis le début (replay)
    pub commands: Vec<Command>,
    /// sons et textes émis depuis le dernier `take_events`
    pub events: Vec<Event>,

    // --- world.ts
    kind_index: HashMap<String, usize>,
    max_body: f64,
    capacity: usize,
    high: usize,
    alive_count: u32,
    /// incrémenté à chaque apparition (le rendu ne retrie la profondeur que s'il change)
    spawn_version: u32,
    kills: [u32; 2],
    group_count: Vec<i32>,
    u: Units,
    free: Vec<usize>,
    sorted_idx: [Vec<i32>; 2],
    sorted_x: [Vec<f32>; 2],
    sorted_count: [usize; 2],
    pending: Vec<usize>,
    hit_buf: Vec<usize>,

    // --- effects.ts
    fx_index: HashMap<String, usize>,
    fx_count: usize,
    fx_cap: usize,
    decals: u32,
    fx: Effects,
    fx_buf: Vec<usize>,
}

macro_rules! grow_all {
    ($s:expr, $cap:expr; $($f:ident),*) => { $( $s.$f.resize($cap, Default::default()); )* };
}

impl Battle {
    /// Construit la bataille (StageBattle) et la met au départ, avec cette graine.
    pub fn new(setup: Setup, seed: u32) -> Self {
        let kind_index = setup.kinds.iter().enumerate().map(|(i, k)| (k.key.clone(), i)).collect();
        let fx_index = setup.fx_kinds.iter().enumerate().map(|(i, k)| (k.name.clone(), i)).collect();
        let mut max_body: f64 = 0.0;
        for k in &setup.kinds {
            max_body = max_body.max(k.body[0].abs()).max(k.body[2].abs());
        }
        let slots = setup.slots.len();
        let mut b = Self {
            setup,
            seed,
            random: Random::new(seed),
            steps: 0,
            time: 0.0,
            mana: 0.0,
            mana_timer: 0.0,
            result: None,
            hero: -1,
            hero_flag: 0.0,
            slot_flag: vec![0.0; slots],
            slot_timer: vec![0.0; slots],
            waves: Vec::new(),
            portals: HashMap::new(),
            boss: Vec::new(),
            commands: Vec::new(),
            events: Vec::new(),
            kind_index,
            max_body,
            capacity: 0,
            high: 0,
            alive_count: 0,
            spawn_version: 0,
            kills: [0, 0],
            group_count: vec![0; 256],
            u: Units::default(),
            free: Vec::new(),
            sorted_idx: [Vec::new(), Vec::new()],
            sorted_x: [Vec::new(), Vec::new()],
            sorted_count: [0, 0],
            pending: Vec::new(),
            hit_buf: Vec::new(),
            fx_index,
            fx_count: 0,
            fx_cap: 0,
            decals: 0,
            fx: Effects::default(),
            fx_buf: Vec::new(),
        };
        b.grow(1024);
        b.fx_grow(256);
        b.reset();
        b
    }

    fn kind_of(&self, i: usize) -> &Kind {
        &self.setup.kinds[self.u.kind[i] as usize]
    }

    // ===================================================================================
    // stage.ts
    // ===================================================================================

    /// Remet la bataille au départ (StageBattle.reset).
    pub fn reset(&mut self) {
        self.random.seed(self.seed);
        self.clear();
        self.steps = 0;
        self.commands.clear();
        self.time = 0.0;
        self.result = None;
        self.mana = 0.0;
        self.mana_timer = 0.0;
        let r = self.setup.rules.clone();
        self.hero_flag = r.START_FLAG;
        self.boss.clear();
        self.portals.clear();
        let hero_key = self.setup.hero.clone();
        self.hero = self.spawn_known(
            &hero_key,
            0,
            -100.0,
            SpawnOpts {
                group: Some(r.HERO_GROUP as f64),
                post: Some(r.START_FLAG),
                role: Some(R_HERO),
                ..Default::default()
            },
        );
        for s in 0..self.setup.slots.len() {
            self.slot_flag[s] = r.START_FLAG;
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
                    role: if boss { Some(R_BOSS) } else { None },
                    ..Default::default()
                },
            );
            if i >= 0 && boss {
                self.boss.push(i as usize);
            }
        }
        for p in self.setup.stage.portals.clone() {
            let y = -LANE_DEPTH - self.random.next() * 5.0;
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
            if i >= 0 {
                self.portals.insert(
                    i as usize,
                    Portal {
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

    fn spawn_known(&mut self, name: &str, team: u8, x: f64, opts: SpawnOpts) -> i32 {
        let Some(&kind) = self.kind_index.get(name) else { return -1 };
        let y = match opts.y {
            Some(y) => y,
            None => -self.random.next() * LANE_DEPTH,
        };
        self.spawn(kind, team, x, y, &opts) as i32
    }

    fn spawn_from_pool(&mut self, pool: &str, level: f64, x: f64, group: u8, post: f64) {
        let list = match self.setup.pools.get(pool).and_then(|p| p.get(&js_key(level))) {
            Some(l) if !l.is_empty() => l.clone(),
            _ => return,
        };
        let pick = list[(self.random.next() * list.len() as f64).floor() as usize].clone();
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
        );
    }

    /// ZBuildPortal.spamUnit (onStructureAction).
    fn portal_action(&mut self, i: usize) {
        if self.result.is_some() {
            return;
        }
        let Some(p) = self.portals.get(&i) else { return };
        let (spawn, level, group) = (p.spawn.clone(), p.level, p.group);
        let max = self.setup.rules.PORTAL_MAX;
        let count = (self.group_count[group as usize] - 1) as f64;
        if count < max {
            let x = self.u.x[i] as f64 - 50.0 + self.random.next() * 100.0;
            self.spawn_from_pool(&spawn, level, x, group, x);
        }
        if count >= max * 0.5 {
            self.command_group(1, group, 100.0);
        }
    }

    /// Drapeau du héros (slot -1) ou d'un groupe (0..5).
    pub fn set_flag(&mut self, slot: i32, x: f64) {
        self.commands.push(Command::Flag { step: self.steps, slot, x });
        let x = x.min(self.setup.length).max(0.0);
        if slot < 0 {
            self.hero_flag = x;
            let g = self.setup.rules.HERO_GROUP;
            self.command_group(0, g, x);
        } else if (slot as usize) < self.setup.slots.len() {
            let s = slot as usize;
            self.slot_flag[s] = x;
            let g = self.setup.slots[s].group;
            self.command_group(0, g, x);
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
        if self.result.is_some() || !self.setup.spells.contains_key(name) || self.mana < cost {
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
    fn build(&mut self, name: &str, x: f64) -> bool {
        let g = self.setup.rules.BUILD_GROUP;
        let mut n = 0.0;
        for i in 0..self.high {
            if self.u.alive[i] != 0 && self.u.team[i] == 0 && self.u.group[i] == g && self.u.state[i] != DEAD {
                n += 1.0;
            }
        }
        if n >= self.setup.rules.MAX_BUILDINGS {
            return false;
        }
        let y = -LANE_DEPTH - self.random.next() * 5.0;
        self.spawn_known(
            name,
            0,
            x,
            SpawnOpts {
                group: Some(g as f64),
                y: Some(y),
                ..Default::default()
            },
        ) >= 0
    }

    /// onDeath.
    fn on_death(&mut self, i: usize) {
        if self.result.is_some() {
            return;
        }
        if i as i32 == self.hero {
            self.result = Some(Outcome::Lose);
        } else if let Some(p) = self.boss.iter().position(|&b| b == i) {
            self.boss.remove(p);
            if self.boss.is_empty() {
                self.result = Some(Outcome::Win);
            }
        }
    }

    /// Un pas de simulation (StageBattle.step).
    pub fn step(&mut self) {
        self.steps += 1;
        if self.result.is_none() {
            self.time += DT;
            self.mana_timer += DT;
            while self.mana_timer >= 24.0 / FLASH_FPS {
                self.mana_timer -= 24.0 / FLASH_FPS;
                self.mana = self.setup.mana_max.min(self.mana + 1.0);
            }
            for s in 0..self.setup.slots.len() {
                let slot = self.setup.slots[s].clone();
                if self.group_count[slot.group as usize] as f64 >= slot.pop {
                    continue;
                }
                self.slot_timer[s] -= DT;
                if self.slot_timer[s] > 0.0 {
                    continue;
                }
                self.slot_timer[s] = slot.spawn_delay * 24.0 / FLASH_FPS;
                let y = -self.random.next() * LANE_DEPTH;
                let post = self.slot_flag[s] - 50.0 + self.random.next() * 100.0;
                self.spawn(
                    slot.kind,
                    0,
                    -100.0,
                    y,
                    &SpawnOpts {
                        group: Some(slot.group as f64),
                        post: Some(post),
                        ..Default::default()
                    },
                );
            }
            let wave_group = self.setup.rules.WAVE_GROUP;
            for w in 0..self.waves.len() {
                if self.group_count[wave_group as usize] as f64 >= self.setup.rules.WAVE_MAX {
                    continue;
                }
                self.waves[w].timer -= DT;
                if self.waves[w].timer > 0.0 {
                    continue;
                }
                self.waves[w].timer = self.waves[w].delay + self.random.next() * 50.0 / FLASH_FPS;
                let (pool, level) = (self.waves[w].pool.clone(), self.waves[w].level);
                let x = self.setup.length + 100.0 + self.random.next() * 100.0;
                let post = self.random.next() * 100.0 - 50.0;
                self.spawn_from_pool(&pool, level, x, wave_group, post);
            }
        }
        self.world_step();
        if self.hero >= 0 && self.u.state[self.hero as usize] == DEAD && self.result.is_none() {
            self.result = Some(Outcome::Lose);
        }
    }

    /// Sons et textes émis depuis le dernier appel.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn sound(&mut self, name: &str, volume: f64, x: f64) {
        self.events.push(Event::Sound(name.to_string(), volume, x));
    }

    /// setHitDamageText : texte au-dessus de l'unité e.
    fn say(&mut self, e: usize, text: String, style: f64) {
        let b = self.kind_of(e).body;
        let y = self.u.y[e] as f64 + self.u.lift[e] as f64 - (b[3] - b[1]) * self.u.scale[e] as f64;
        self.events.push(Event::Text(text, style, self.u.x[e] as f64, y));
    }

    /// Valeur n° `id` de l'état, pour le jeu web (wasm.rs) : voir `SCALARS` dans src/game/rustSim.ts.
    pub fn scalar(&self, id: u32) -> f64 {
        match id {
            0 => self.steps as f64,
            1 => self.time,
            2 => self.mana,
            3 => self.mana_timer,
            4 => match self.result {
                None => 0.0,
                Some(Outcome::Win) => 1.0,
                Some(Outcome::Lose) => 2.0,
            },
            5 => self.high as f64,
            6 => self.fx_count as f64,
            7 => self.alive_count as f64,
            8 => self.kills[0] as f64,
            9 => self.kills[1] as f64,
            10 => self.spawn_version as f64,
            11 => self.random.state as f64,
            12 => self.hero as f64,
            _ => f64::NAN,
        }
    }

    /// Adresse du tableau n° `id` (unités, puis effets, puis effectifs des groupes), pour que le
    /// jeu web le lise dans la mémoire du module : voir `UNIT_ARRAYS` et `FX_ARRAYS` dans
    /// src/game/rustSim.ts. Valable jusqu'au prochain pas (les tableaux peuvent grandir).
    pub fn array_ptr(&self, id: u32) -> *const u8 {
        let u = &self.u;
        let f = &self.fx;
        macro_rules! p {
            ($v:expr) => {
                $v.as_ptr() as *const u8
            };
        }
        match id {
            0 => p!(u.alive),
            1 => p!(u.team),
            2 => p!(u.kind),
            3 => p!(u.state),
            4 => p!(u.anim),
            5 => p!(u.group),
            6 => p!(u.role),
            7 => p!(u.dir),
            8 => p!(u.next_event),
            9 => p!(u.x),
            10 => p!(u.prev_x),
            11 => p!(u.y),
            12 => p!(u.lift),
            13 => p!(u.prev_lift),
            14 => p!(u.lift_v),
            15 => p!(u.vx),
            16 => p!(u.hp),
            17 => p!(u.max_hp),
            18 => p!(u.atk),
            19 => p!(u.scale),
            20 => p!(u.speed),
            21 => p!(u.post),
            22 => p!(u.move_to),
            23 => p!(u.action_timer),
            24 => p!(u.anim_time),
            25 => p!(u.t_rage),
            26 => p!(u.t_shield),
            27 => p!(u.t_regen),
            28 => p!(u.t_recover),
            29 => p!(u.t_regen2),
            30 => p!(u.t_burn),
            31 => p!(u.t_poison),
            32 => p!(u.t_freeze),
            33 => p!(u.t_shock),
            34 => p!(u.burn_dmg),
            35 => p!(u.poison_dmg),
            36 => p!(u.fresh),
            100 => p!(f.kind),
            101 => p!(f.mode),
            102 => p!(f.team),
            103 => p!(f.owner),
            104 => p!(f.x),
            105 => p!(f.y),
            106 => p!(f.prev_x),
            107 => p!(f.prev_y),
            108 => p!(f.vx),
            109 => p!(f.vy),
            110 => p!(f.rot),
            111 => p!(f.scale),
            112 => p!(f.flip),
            113 => p!(f.frame),
            114 => p!(f.life),
            115 => p!(f.atk),
            116 => p!(f.atk_b),
            117 => p!(f.fixed),
            118 => p!(f.gore),
            200 => p!(self.group_count),
            _ => std::ptr::null(),
        }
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
    /// Vie du héros, de 0 à 1 (heroHp).
    pub fn hero_hp(&self) -> f64 {
        match usize::try_from(self.hero) {
            Ok(i) => f64::from(self.u.hp[i]) / f64::from(self.u.max_hp[i]),
            Err(_) => 0.0,
        }
    }
    /// Temps (s) avant le prochain renfort du groupe n.
    pub fn slot_timer(&self, n: usize) -> f64 {
        self.slot_timer[n]
    }
    /// Index du héros (-1 avant le départ).
    pub fn hero(&self) -> i32 {
        self.hero
    }
    pub fn setup(&self) -> &Setup {
        &self.setup
    }
    /// Effectif vivant de chaque groupe (barre de bataille).
    pub fn group_count(&self, group: u8) -> i32 {
        self.group_count[group as usize]
    }
    /// Teinte d'état à afficher (TINTS de world.ts : brûlure, poison, gel, foudre, rage,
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
    /// Zone touchée par un sort autour du point visé (Effects.spellArea) : (x0, x1, allié).
    pub fn spell_area(&self, name: &str) -> Option<(f64, f64, bool)> {
        let s = self.setup.spells.get(name)?;
        if s.kind == "firstaid" || s.kind == "build" {
            return None;
        }
        let ally = matches!(s.kind.as_str(), "heal" | "rage" | "shield" | "regen");
        if s.kind == "arrows" {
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
        if s.kind == "meteor" {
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

    /// Empreinte de l'état (StageBattle.checksum) : mêmes champs, même ordre.
    pub fn checksum(&self) -> u32 {
        let (n, m) = (self.high, self.fx_count);
        let head: Vec<u8> = [
            self.steps as f64,
            self.time,
            self.mana,
            self.mana_timer,
            self.random.state as f64,
            n as f64,
            m as f64,
            self.alive_count as f64,
            self.kills[0] as f64,
            self.kills[1] as f64,
        ]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
        let u = &self.u;
        let f = &self.fx;
        let b8 = |v: &Vec<u8>, n: usize| v[..n].to_vec();
        let bi8 = |v: &Vec<i8>, n: usize| v[..n].iter().map(|&x| x as u8).collect::<Vec<u8>>();
        let b32 = |v: &Vec<f32>, n: usize| v[..n].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let mut chunks: Vec<Vec<u8>> = vec![head];
        for v in [&u.alive, &u.team, &u.kind, &u.state, &u.anim, &u.group, &u.role] {
            chunks.push(b8(v, n));
        }
        chunks.push(bi8(&u.dir, n));
        chunks.push(b8(&u.next_event, n));
        for v in [
            &u.x,
            &u.prev_x,
            &u.y,
            &u.lift,
            &u.prev_lift,
            &u.lift_v,
            &u.vx,
            &u.hp,
            &u.max_hp,
            &u.atk,
            &u.scale,
            &u.speed,
            &u.post,
            &u.move_to,
            &u.action_timer,
            &u.anim_time,
            &u.t_rage,
            &u.t_shield,
            &u.t_regen,
            &u.t_recover,
            &u.t_regen2,
            &u.t_burn,
            &u.t_poison,
            &u.t_freeze,
            &u.t_shock,
            &u.burn_dmg,
            &u.poison_dmg,
        ] {
            chunks.push(b32(v, n));
        }
        chunks.push(f.kind[..m].iter().flat_map(|x| x.to_le_bytes()).collect());
        chunks.push(b8(&f.mode, m));
        chunks.push(b8(&f.team, m));
        chunks.push(f.owner[..m].iter().flat_map(|x| x.to_le_bytes()).collect());
        for v in [&f.x, &f.y, &f.prev_x, &f.prev_y, &f.vx, &f.vy, &f.rot, &f.scale] {
            chunks.push(b32(v, m));
        }
        chunks.push(bi8(&f.flip, m));
        for v in [&f.frame, &f.life, &f.atk, &f.atk_b] {
            chunks.push(b32(v, m));
        }
        chunks.push(b8(&f.fixed, m));
        chunks.push(b8(&f.gore, m));
        fingerprint(chunks.iter().map(|c| c.as_slice()))
    }

    // ===================================================================================
    // world.ts
    // ===================================================================================

    fn grow(&mut self, min: usize) {
        let mut cap = self.capacity.max(1024);
        while cap < min {
            cap *= 2;
        }
        let u = &mut self.u;
        grow_all!(u, cap; alive, team, kind, state, anim, group, role, dir, next_event, x, prev_x, y, lift, prev_lift, lift_v, vx, hp,
            max_hp, atk, scale, speed, post, move_to, action_timer, anim_time, t_rage, t_shield, t_regen, t_recover, t_regen2, t_burn,
            t_poison, t_freeze, t_shock, burn_dmg, poison_dmg, fresh);
        for t in 0..2 {
            self.sorted_idx[t].resize(cap, 0);
            self.sorted_x[t] = vec![0.0; cap];
        }
        self.capacity = cap;
    }

    fn spawn(&mut self, kind_id: usize, team: u8, x: f64, y: f64, opts: &SpawnOpts) -> usize {
        let i = match self.free.pop() {
            Some(i) => i,
            None => {
                if self.high == self.capacity {
                    self.grow(self.high + 1);
                }
                self.high += 1;
                self.high - 1
            }
        };
        let k = &self.setup.kinds[kind_id];
        let (structure, k_hp, k_attack, k_speed) = (k.structure, k.hp, k.attack, k.speed);
        let u = &mut self.u;
        u.alive[i] = 1;
        u.team[i] = team;
        u.kind[i] = kind_id as u8;
        u.group[i] = opts.group.unwrap_or(0.0) as u8;
        u.role[i] = opts.role.unwrap_or(if structure { R_STRUCTURE } else { R_UNIT });
        u.dir[i] = if team == 0 { 1 } else { -1 };
        u.x[i] = x as f32;
        u.prev_x[i] = x as f32;
        u.y[i] = y as f32;
        u.lift[i] = 0.0;
        u.prev_lift[i] = 0.0;
        u.lift_v[i] = 0.0;
        u.vx[i] = 0.0;
        let hp = or_js(opts.hp, k_hp) as f32;
        u.hp[i] = hp;
        u.max_hp[i] = hp;
        u.atk[i] = or_js(opts.attack, k_attack) as f32;
        u.scale[i] = or_js(opts.scale, 1.0) as f32;
        u.speed[i] = (k_speed + self.random.next() * 0.5 * FLASH_FPS) as f32;
        let post = opts.post.unwrap_or(x) as f32;
        u.post[i] = post;
        u.move_to[i] = post;
        u.action_timer[i] = (self.random.next() * AI_DELAY) as f32;
        for t in [
            &mut u.t_recover,
            &mut u.t_regen2,
            &mut u.t_rage,
            &mut u.t_shield,
            &mut u.t_regen,
            &mut u.t_burn,
            &mut u.t_poison,
            &mut u.t_freeze,
            &mut u.t_shock,
        ] {
            t[i] = 0.0;
        }
        self.set_anim(i, IDLE, A_STANDBY);
        self.u.anim_time[i] = self.random.next() as f32;
        self.alive_count += 1;
        self.spawn_version = self.spawn_version.wrapping_add(1);
        self.u.fresh[i] = 1;
        self.pending.push(i);
        i
    }

    fn clear(&mut self) {
        self.u.alive.iter_mut().for_each(|v| *v = 0);
        self.free.clear();
        self.high = 0;
        self.alive_count = 0;
        self.kills = [0, 0];
        self.spawn_version = self.spawn_version.wrapping_add(1);
        self.u.fresh.iter_mut().for_each(|v| *v = 0);
        self.pending.clear();
        self.sorted_count = [0, 0];
        self.group_count.iter_mut().for_each(|v| *v = 0);
        self.fx_count = 0;
        self.decals = 0;
    }

    /// commandMove : nouveau poste pour un groupe (± 50 px, sauf le héros).
    fn command_group(&mut self, team: u8, group: u8, x: f64) {
        for i in 0..self.high {
            if self.u.alive[i] != 0 && self.u.team[i] == team && self.u.group[i] == group && self.u.state[i] != DEAD {
                let p = if self.u.role[i] == R_HERO {
                    x
                } else {
                    x - 50.0 + self.random.next() * 100.0
                } as f32;
                self.u.post[i] = p;
                self.u.move_to[i] = p;
            }
        }
    }

    fn remove(&mut self, i: usize) {
        self.u.alive[i] = 0;
        self.free.push(i);
        self.alive_count -= 1;
    }

    fn set_anim(&mut self, i: usize, state: u8, anim: u8) {
        self.u.state[i] = state;
        self.u.anim[i] = anim;
        self.u.anim_time[i] = 0.0;
    }

    fn anim_duration(&self, i: usize) -> f64 {
        self.kind_of(i).anims[self.u.anim[i] as usize].length / self.setup.fps
    }

    fn is_alive_unit(&self, i: i32) -> bool {
        i >= 0 && self.u.alive[i as usize] == 1 && self.u.state[i as usize] != DEAD
    }

    fn attack_of(&self, i: usize) -> f64 {
        if self.u.t_rage[i] > 0.0 {
            self.u.atk[i] as f64 * 1.5
        } else {
            self.u.atk[i] as f64
        }
    }

    fn body_height(&self, i: usize) -> f64 {
        let b = self.kind_of(i).body;
        (b[3] - b[1]) * self.u.scale[i] as f64
    }

    fn build_targets(&mut self) {
        if self.pending.len() > 256 {
            self.full_sort();
        } else {
            for t in 0..2 {
                let mut n = 0;
                for j in 0..self.sorted_count[t] {
                    let i = self.sorted_idx[t][j] as usize;
                    if self.u.alive[i] != 0 && self.u.fresh[i] == 0 && self.u.state[i] != DEAD && self.u.team[i] as usize == t {
                        self.sorted_idx[t][n] = i as i32;
                        n += 1;
                    }
                }
                for j in 0..self.pending.len() {
                    let i = self.pending[j];
                    if self.u.alive[i] != 0 && self.u.team[i] as usize == t && self.u.state[i] != DEAD {
                        self.sorted_idx[t][n] = i as i32;
                        n += 1;
                    }
                }
                let idx = &mut self.sorted_idx[t];
                for j in 1..n {
                    let v = idx[j];
                    let vx = self.u.x[v as usize];
                    let mut k = j as isize - 1;
                    while k >= 0 && self.u.x[idx[k as usize] as usize] > vx {
                        idx[(k + 1) as usize] = idx[k as usize];
                        k -= 1;
                    }
                    idx[(k + 1) as usize] = v;
                }
                self.sorted_count[t] = n;
            }
        }
        for &i in &self.pending {
            self.u.fresh[i] = 0;
        }
        self.pending.clear();
        for t in 0..2 {
            for j in 0..self.sorted_count[t] {
                self.sorted_x[t][j] = self.u.x[self.sorted_idx[t][j] as usize];
            }
        }
    }

    fn full_sort(&mut self) {
        let mut keys: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for i in 0..self.high {
            if self.u.alive[i] == 0 || self.u.state[i] == DEAD {
                continue;
            }
            let t = self.u.team[i] as usize;
            let v = (self.u.x[i] as f64 + 10000.0) * 16.0;
            keys[t].push((v + 0.5).floor() * 1_048_576.0 + i as f64);
        }
        for (t, keys) in keys.iter_mut().enumerate() {
            keys.sort_by(|a, b| a.partial_cmp(b).unwrap());
            self.sorted_count[t] = keys.len();
            for (j, k) in keys.iter().enumerate() {
                self.sorted_idx[t][j] = (k % 1_048_576.0) as i32;
            }
        }
    }

    fn lower_bound(&self, t: usize, v: f64) -> usize {
        let xs = &self.sorted_x[t];
        let (mut lo, mut hi) = (0, self.sorted_count[t]);
        while lo < hi {
            let m = (lo + hi) >> 1;
            if (xs[m] as f64) < v {
                lo = m + 1;
            } else {
                hi = m;
            }
        }
        lo
    }

    fn body_x(&self, e: usize) -> (f64, f64) {
        let b = self.kind_of(e).body;
        let (ex, ed, es) = (self.u.x[e] as f64, self.u.dir[e], self.u.scale[e] as f64);
        if ed < 0 {
            (ex + b[0] * es, ex + b[2] * es)
        } else {
            (ex - b[2] * es, ex - b[0] * es)
        }
    }

    /// Ennemis dont le corps touche la zone `area` de l'unité i regardant vers `dir`.
    fn enemies_in_box(&mut self, i: usize, area: Box4, dir: f64, max: usize) -> usize {
        let (x, s) = (self.u.x[i] as f64, self.u.scale[i] as f64);
        let h0 = if dir < 0.0 { x + area[0] * s } else { x - area[2] * s };
        let h1 = if dir < 0.0 { x + area[2] * s } else { x - area[0] * s };
        let t = 1 - self.u.team[i] as usize;
        let n = self.sorted_count[t];
        self.hit_buf.clear();
        let mut found = 0;
        let mut j = self.lower_bound(t, h0 - self.max_body * 1.5);
        while j < n && self.sorted_x[t][j] as f64 <= h1 + self.max_body * 1.5 {
            let e = self.sorted_idx[t][j] as usize;
            let (bx0, bx1) = self.body_x(e);
            if bx1 >= h0 && bx0 <= h1 {
                self.hit_buf.push(e);
                found += 1;
                if found >= max {
                    break;
                }
            }
            j += 1;
        }
        found
    }

    /// Unités de l'équipe `team` dont le corps touche le rectangle (projectiles, sorts).
    #[allow(clippy::too_many_arguments)]
    fn units_in_rect(&self, team: usize, x0: f64, y0: f64, x1: f64, y1: f64, max: usize, out: &mut Vec<usize>) -> usize {
        let n = self.sorted_count[team];
        out.clear();
        let mut found = 0;
        let mut j = self.lower_bound(team, x0 - self.max_body * 1.5);
        while j < n && self.sorted_x[team][j] as f64 <= x1 + self.max_body * 1.5 {
            let e = self.sorted_idx[team][j] as usize;
            j += 1;
            if self.u.state[e] == DEAD {
                continue;
            }
            let (bx0, bx1) = self.body_x(e);
            if bx1 < x0 || bx0 > x1 {
                continue;
            }
            let b = self.kind_of(e).body;
            let s = self.u.scale[e] as f64;
            let base = self.u.y[e] as f64 + self.u.lift[e] as f64;
            let (top, bottom) = (base + b[1] * s, base + b[3] * s);
            if bottom < y0 || top > y1 {
                continue;
            }
            out.push(e);
            found += 1;
            if found >= max {
                break;
            }
        }
        found
    }

    fn target_in_reach(&mut self, i: usize) -> i32 {
        let reach = self.kind_of(i).reach;
        let dir = self.u.dir[i] as f64;
        if self.enemies_in_box(i, reach, dir, 1) > 0 {
            self.hit_buf[0] as i32
        } else {
            -1
        }
    }

    fn enemy_near_post(&self, i: usize) -> f64 {
        let t = 1 - self.u.team[i] as usize;
        let p = self.u.post[i] as f64;
        let j = self.lower_bound(t, p - SIGHT);
        let xs = &self.sorted_x[t];
        if j < self.sorted_count[t] && xs[j] as f64 <= p + SIGHT {
            let mut best = xs[j] as f64;
            let mut best_d = (best - p).abs();
            let mut k = j + 1;
            while k < self.sorted_count[t] && xs[k] as f64 <= p + SIGHT {
                let d = (xs[k] as f64 - p).abs();
                if d < best_d {
                    best_d = d;
                    best = xs[k] as f64;
                }
                k += 1;
            }
            return best;
        }
        f64::NAN
    }

    /// setHitTest : coup d'une unité (ou de son projectile / sa magie).
    #[allow(clippy::too_many_arguments)]
    fn hit_by(&mut self, team: u8, atk: f64, attack_type: &str, elemental: &str, dir: f64, e: usize, h: &HitParams, atk_building: f64) {
        if !self.is_alive_unit(e as i32) || self.u.team[e] == team {
            return;
        }
        let ke = self.kind_of(e);
        let (resist, reduce) = (ke.resist.get(attack_type).copied().unwrap_or(0.0), ke.reduce_damage);
        let mut dmg = atk * h.mult + self.random.next() * 10.0;
        if self.u.role[e] == R_STRUCTURE {
            dmg += atk_building * h.mult;
        }
        dmg -= dmg * resist_mult(resist);
        dmg -= dmg * reduce;
        if self.u.t_shield[e] > 0.0 {
            dmg *= 0.5;
        }
        if self.random.next() <= 0.05 {
            dmg *= 2.0;
        }
        dmg = dmg.floor();
        if dmg < 0.0 {
            return;
        }
        self.apply_damage(e, dmg, team as usize);
        self.say(e, format!("-{}", js_num(dmg)), 0.0);
        self.bleed(e);
        if self.u.state[e] == DEAD {
            self.fatality(e, h.fatality);
            return;
        }
        self.reactions(e, dmg, &h.effect, h.impact, dir * h.push.abs(), elemental);
    }

    /// setDamageHit : dégâts fixes (sorts).
    #[allow(clippy::too_many_arguments)]
    fn hit_fixed(&mut self, e: usize, damage: f64, effect: &str, elemental: &str, impact: f64, push: f64, fatality: f64) {
        if !self.is_alive_unit(e as i32) {
            return;
        }
        let mut dmg = damage + self.random.next() * 10.0;
        if self.random.next() <= 0.05 {
            dmg *= 2.0;
        }
        dmg = dmg.floor();
        let by = 1 - self.u.team[e] as usize;
        self.apply_damage(e, dmg, by);
        self.say(e, format!("-{}", js_num(dmg)), 0.0);
        self.bleed(e);
        if self.u.state[e] == DEAD {
            self.fatality(e, fatality);
            return;
        }
        let push = 1.0 + self.random.next() * push;
        self.reactions(e, dmg, effect, impact, push, elemental);
    }

    fn fatality(&mut self, e: usize, fatality: f64) {
        let k = self.kind_of(e);
        if !k.can_hit || self.u.role[e] == R_STRUCTURE {
            return;
        }
        let chance = (fatality - k.guard.get("fatality").copied().unwrap_or(0.0)).max(0.0);
        if chance <= 0.0 || self.random.next() > chance {
            return;
        }
        let k = self.kind_of(e);
        let (b, parts) = (k.body, k.body_parts.clone());
        let h = (b[3] - b[1]) * self.u.scale[e] as f64;
        let flying = self.u.lift[e] < -1.0;
        let x = self.u.x[e] as f64;
        let base = self.u.y[e] as f64 + self.u.lift[e] as f64;
        self.fx_body_break(&parts, x, base, base - h * 0.5, flying);
        self.remove(e);
    }

    fn apply_damage(&mut self, e: usize, dmg: f64, by_team: usize) {
        self.u.hp[e] = (self.u.hp[e] as f64 - dmg) as f32;
        if self.u.hp[e] <= 0.0 {
            self.u.hp[e] = 0.0;
            self.kills[by_team] += 1;
            self.u.lift[e] = 0.0;
            self.u.lift_v[e] = 0.0;
            self.set_anim(e, DEAD, A_DEAD);
            if self.u.role[e] == R_HERO || self.u.role[e] == R_BOSS {
                let name = if self.u.team[e] == 0 { "hit_slayhero" } else { "hit_slayhero2" };
                self.sound(name, 0.8, self.u.x[e] as f64);
            }
            self.on_death(e);
        }
    }

    fn bleed(&mut self, e: usize) {
        let k = self.kind_of(e);
        if k.blood.is_empty() {
            return;
        }
        let (blood, b) = (k.blood.clone(), k.body);
        let s = self.u.scale[e] as f64;
        let h = (b[3] - b[1]) * s;
        let off = 20.0 + self.random.next() * 50f64.min(h - 20.0);
        let y = self.u.y[e] as f64 + self.u.lift[e] as f64;
        let big = if self.random.next() < 0.3 { 1 } else { 2 };
        let (x, dir) = (self.u.x[e] as f64, self.u.dir[e] as f64);
        self.fx_blood(&blood, big, x, y - off, dir);
        if self.u.state[e] != FLY {
            let y = self.u.y[e] as f64;
            self.fx_blood_splat(&blood, x, y);
        }
    }

    fn reactions(&mut self, e: usize, dmg: f64, effect: &str, impact: f64, push: f64, elemental: &str) {
        let ke = self.kind_of(e);
        if self.u.role[e] == R_STRUCTURE || !ke.can_hit {
            return;
        }
        let guard = |name: &str| ke.guard.get(name).copied().unwrap_or(0.0);
        let chance = (impact - guard(effect)).max(0.0);
        let guard_el = guard(match elemental {
            "fire" => "burn",
            "ice" => "freeze",
            "thunder" => "shock",
            other => other,
        });
        if self.random.next() <= chance {
            self.hit_state(e, effect, push);
        } else if effect == "fly" && self.random.next() <= chance {
            self.hit_state(e, "stun", push);
        }
        if !elemental.is_empty() && self.random.next() > guard_el {
            let u = &self.u;
            let said = match elemental {
                "fire" if u.t_burn[e] <= 0.0 => Some(("BURN", 1.0)),
                "poison" if u.t_poison[e] <= 0.0 => Some(("POISON", 3.0)),
                "ice" if u.t_freeze[e] <= 0.0 => Some(("FREEZE", 4.0)),
                "thunder" if u.t_shock[e] <= 0.0 => Some(("STUN", 5.0)),
                _ => None,
            };
            if let Some((text, style)) = said {
                self.say(e, text.to_string(), style);
            }
            let u = &mut self.u;
            match elemental {
                "fire" => {
                    u.burn_dmg[e] = (dmg * 0.2) as f32;
                    u.t_burn[e] = DOT_TIME as f32;
                    u.t_poison[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                "poison" => {
                    u.poison_dmg[e] = (dmg * 0.2) as f32;
                    u.t_poison[e] = DOT_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                "ice" => {
                    u.t_freeze[e] = STUN_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_poison[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                "thunder" => {
                    u.t_shock[e] = STUN_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_poison[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                }
                _ => {}
            }
        }
    }

    fn hit_state(&mut self, e: usize, effect: &str, push: f64) {
        if effect == "fly" {
            self.u.vx[e] = (-1.0 + self.random.next() * 2.0 + push) as f32;
            self.u.lift_v[e] = (-(8.0 + self.random.next() * 2.0 + push.abs())) as f32;
            self.u.lift[e] = (self.u.lift[e] as f64 + self.u.lift_v[e] as f64 * 0.5) as f32;
            self.set_anim(e, FLY, A_FLY);
        } else if effect == "stun" {
            self.u.vx[e] = push as f32;
            self.set_anim(e, HIT, A_HIT);
        }
    }

    fn heal(&mut self, e: i32, amount: f64) {
        if !self.is_alive_unit(e) {
            return;
        }
        let e = e as usize;
        self.u.hp[e] = (self.u.max_hp[e] as f64).min(self.u.hp[e] as f64 + amount) as f32;
        self.say(e, format!("+{}", js_num(amount.floor())), 2.0);
    }

    fn set_buff(&mut self, e: usize, kind: &str) {
        if !self.is_alive_unit(e as i32) || self.u.role[e] == R_STRUCTURE {
            return;
        }
        let said = match kind {
            "rage" if self.u.t_rage[e] <= 0.0 => Some(("RAGE", 1.0)),
            "shield" if self.u.t_shield[e] <= 0.0 => Some(("SHIELD", 5.0)),
            "regen" if self.u.t_regen[e] <= 0.0 => Some(("REGEN", 2.0)),
            _ => None,
        };
        if let Some((text, style)) = said {
            self.say(e, text.to_string(), style);
        }
        self.u.t_rage[e] = if kind == "rage" { BUFF_TIME as f32 } else { 0.0 };
        self.u.t_shield[e] = if kind == "shield" { BUFF_TIME as f32 } else { 0.0 };
        self.u.t_regen[e] = if kind == "regen" { BUFF_TIME as f32 } else { 0.0 };
    }

    /// updateTimerStat : une minuterie d'état passe-t-elle un multiple de 60 images ?
    fn tick_timer(t: &mut [f32], i: usize) -> bool {
        let before = t[i] as f64;
        t[i] = (before - FF).max(0.0) as f32;
        before > 0.0 && (before / DOT_PERIOD).floor() != (t[i] as f64 / DOT_PERIOD).floor()
    }

    fn update_timers(&mut self, i: usize) {
        let by = 1 - self.u.team[i] as usize;
        if Self::tick_timer(&mut self.u.t_burn, i) && self.u.state[i] != DEAD {
            let d = (self.u.burn_dmg[i] as f64 * (1.0 + self.random.next() * 0.2)).floor();
            self.apply_damage(i, d, by);
            self.say(i, format!("-{}", js_num(d)), 1.0);
        }
        if Self::tick_timer(&mut self.u.t_poison, i) && self.u.state[i] != DEAD {
            let d = (self.u.poison_dmg[i] as f64 * (1.0 + self.random.next() * 0.2)).floor();
            self.apply_damage(i, d, by);
            self.say(i, format!("-{}", js_num(d)), 3.0);
        }
        if Self::tick_timer(&mut self.u.t_regen, i) {
            let amount = self.u.max_hp[i] as f64 * 0.05;
            self.heal(i as i32, amount);
        }
        if self.u.state[i] == IDLE && self.u.role[i] != R_STRUCTURE {
            self.u.t_recover[i] = (self.u.t_recover[i] as f64 - FF) as f32;
            if self.u.t_recover[i] <= 0.0 {
                self.u.t_recover[i] = 24.0;
                self.u.hp[i] = (self.u.max_hp[i] as f64).min(self.u.hp[i] as f64 + 10.0) as f32;
            }
        }
        let regen = self.kind_of(i).regen;
        if regen > 0.0 {
            self.u.t_regen2[i] = (self.u.t_regen2[i] as f64 - FF) as f32;
            if self.u.t_regen2[i] <= 0.0 {
                self.u.t_regen2[i] = 24.0 * 5.0;
                self.heal(i as i32, regen);
            }
        }
        let u = &mut self.u;
        for t in [&mut u.t_rage, &mut u.t_shield, &mut u.t_freeze, &mut u.t_shock] {
            t[i] = (t[i] as f64 - FF).max(0.0) as f32;
        }
    }

    fn attack_delay(&mut self, wait_action: f64) -> f64 {
        (wait_action * 24.0 + self.random.next() * 24.0) / FLASH_FPS
    }

    /// World.step.
    fn world_step(&mut self) {
        self.build_targets();
        self.group_count.iter_mut().for_each(|v| *v = 0);
        let mut i = 0;
        while i < self.high {
            self.unit_step(i);
            i += 1;
        }
        self.fx_step();
    }

    fn unit_step(&mut self, i: usize) {
        if self.u.alive[i] == 0 {
            return;
        }
        self.u.prev_x[i] = self.u.x[i];
        self.u.prev_lift[i] = self.u.lift[i];
        let kind = self.u.kind[i] as usize;
        let before = self.u.anim_time[i] as f64;
        self.u.anim_time[i] = (before + DT) as f32;
        self.u.action_timer[i] = (self.u.action_timer[i] as f64 - DT) as f32;

        if self.u.state[i] == DEAD {
            if self.u.role[i] != R_STRUCTURE && self.u.role[i] != R_HERO && self.u.anim_time[i] as f64 > self.anim_duration(i) + FADE_TIME {
                self.remove(i);
            }
            return;
        }
        self.group_count[self.u.group[i] as usize] += 1;
        self.update_timers(i);
        if self.u.state[i] == DEAD {
            return;
        }
        let st = self.u.state[i];
        let (k_reach, k_cooldown, k_attacks, k_ranged, k_speed) = {
            let k = &self.setup.kinds[kind];
            (k.reach, k.cooldown, k.attacks, k.ranged, k.speed)
        };

        if self.u.role[i] == R_STRUCTURE {
            if st == ATTACK {
                self.run_attack(i, kind, before);
                if self.u.state[i] == ATTACK && self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                    self.set_anim(i, IDLE, A_STANDBY);
                }
            } else if self.u.action_timer[i] <= 0.0 && k_cooldown > 0.0 {
                self.u.action_timer[i] = AI_DELAY as f32;
                let dir = if self.u.dir[i] != 0 { self.u.dir[i] as f64 } else { -1.0 };
                if self.enemies_in_box(i, k_reach, dir, 1) > 0 {
                    self.u.action_timer[i] = self.attack_delay(k_cooldown) as f32;
                    self.u.next_event[i] = 0;
                    self.set_anim(i, ATTACK, A_ATTACK);
                    self.portal_action(i);
                }
            }
            return;
        }

        if st == FLY {
            let u = &mut self.u;
            u.lift_v[i] = (u.lift_v[i] as f64 + 0.9 * FF) as f32;
            u.lift[i] = (u.lift[i] as f64 + u.lift_v[i] as f64 * FF) as f32;
            u.x[i] = (u.x[i] as f64 + u.vx[i] as f64 * FF) as f32;
            if u.lift[i] >= 0.0 {
                u.lift[i] = 0.0;
                u.lift_v[i] = 0.0;
                u.vx[i] = 0.0;
                self.set_anim(i, HIT, A_RECOVER);
                // son d'atterrissage selon la taille de l'unité
                let x = self.u.x[i] as f64;
                match self.setup.kinds[kind].size.as_str() {
                    "small" => self.sound("hit_landing", 1.0, x),
                    "medium" => self.sound("hit_landing2", 0.6, x),
                    _ => self.sound("hit_landing2", 1.0, x),
                }
            }
            return;
        }
        if self.u.vx[i] != 0.0 {
            let u = &mut self.u;
            u.x[i] = (u.x[i] as f64 + u.vx[i] as f64 * FF) as f32;
            u.vx[i] = (u.vx[i] as f64 * DRAG_30) as f32;
            if (u.vx[i] as f64).abs() < 0.05 {
                u.vx[i] = 0.0;
            }
        }
        if self.u.t_freeze[i] > 0.0 || self.u.t_shock[i] > 0.0 {
            if self.u.anim[i] != A_HIT_STUN {
                self.set_anim(i, HIT, A_HIT_STUN);
            }
            return;
        }
        if st == HIT {
            if self.u.anim[i] == A_HIT_STUN || self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                self.set_anim(i, IDLE, A_STANDBY);
            }
            return;
        }
        if st == ATTACK {
            self.run_attack(i, kind, before);
            if self.u.state[i] == ATTACK && self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                self.set_anim(i, IDLE, A_STANDBY);
            }
            return;
        }

        // Move / Idle
        let enemy_side: f64 = if self.u.team[i] == 0 { 1.0 } else { -1.0 };
        let retreating = (self.u.move_to[i] as f64 - self.u.x[i] as f64) * enemy_side < -4.0;
        let ready = self.u.action_timer[i] <= 0.0;
        if !retreating && ready {
            if k_attacks && self.enemies_in_box(i, k_reach, enemy_side, 1) > 0 {
                self.u.dir[i] = enemy_side as i8;
                self.u.action_timer[i] = self.attack_delay(k_cooldown) as f32;
                self.u.next_event[i] = 0;
                self.set_anim(i, ATTACK, A_ATTACK);
                return;
            }
            let target = self.enemy_near_post(i);
            self.u.move_to[i] = if target.is_nan() { self.u.post[i] } else { target as f32 };
            self.u.action_timer[i] = AI_DELAY as f32;
        }
        let delta = self.u.move_to[i] as f64 - self.u.x[i] as f64;
        let may_move = !k_ranged || st == MOVE || retreating || ready || self.enemies_in_box(i, k_reach, enemy_side, 1) == 0;
        if delta.abs() > 4.0 && k_speed > 0.0 && may_move {
            let d = if delta > 0.0 { 1.0 } else { -1.0 };
            self.u.dir[i] = d as i8;
            let step_x = self.u.speed[i] as f64 * DT;
            self.u.x[i] = if delta.abs() <= step_x {
                self.u.move_to[i]
            } else {
                (self.u.x[i] as f64 + d * step_x) as f32
            };
            if st != MOVE {
                self.set_anim(i, MOVE, A_MOVE);
            }
        } else {
            self.u.dir[i] = enemy_side as i8;
            if st != IDLE {
                self.set_anim(i, IDLE, A_STANDBY);
            }
        }
    }

    /// Événements de l'attaque en cours franchis pendant ce pas.
    fn run_attack(&mut self, i: usize, kind: usize, before: f64) {
        loop {
            let ne = self.u.next_event[i] as usize;
            let Some(ev) = self.setup.kinds[kind].events.get(ne).cloned() else {
                return;
            };
            let time = ev.time();
            if !(before < time && self.u.anim_time[i] as f64 >= time) {
                return;
            }
            self.u.next_event[i] = self.u.next_event[i].wrapping_add(1);
            match ev {
                AttackEvent::Hit { hit, area, fx, sounds, .. } => {
                    let dir = self.u.dir[i] as f64;
                    let n = self.enemies_in_box(i, area, dir, hit.max_targets);
                    let targets: Vec<usize> = self.hit_buf[..n].to_vec();
                    let (attack_type, elemental, atk_b) = {
                        let k = &self.setup.kinds[kind];
                        (k.attack_type.clone(), k.elemental.clone(), k.attack_building)
                    };
                    for e in targets {
                        let atk = self.attack_of(i);
                        let dir = self.u.dir[i] as f64;
                        self.hit_by(self.u.team[i], atk, &attack_type, &elemental, dir, e, &hit, atk_b);
                    }
                    if n > 0 {
                        if let Some(f) = fx {
                            let (x, y, dir, s) = (self.u.x[i] as f64, self.u.y[i] as f64, self.u.dir[i] as f64, self.u.scale[i] as f64);
                            self.fx_visual(&f.name, x - dir * f.dx * s, y + f.dy * s, dir, f.scale);
                        }
                        for (name, vol) in sounds.iter().flatten() {
                            self.sound(name, *vol, self.u.x[i] as f64);
                        }
                    }
                }
                AttackEvent::Sound { name, volume, .. } => self.sound(&name, volume, self.u.x[i] as f64),
                AttackEvent::Shot {
                    ammo,
                    dy,
                    speed,
                    speed_rand,
                    aimed,
                    ..
                } => {
                    let sp = speed + self.random.next() * speed_rand;
                    self.fx_shoot(i, &ammo, dy, sp, aimed);
                }
                AttackEvent::Magic { .. } => self.fx_magic(i),
            }
            if self.u.state[i] != ATTACK {
                return;
            }
        }
    }

    // ===================================================================================
    // effects.ts
    // ===================================================================================

    fn fx_grow(&mut self, n: usize) {
        let mut cap = self.fx_cap.max(256);
        while cap < n {
            cap *= 2;
        }
        let f = &mut self.fx;
        grow_all!(f, cap; kind, mode, team, owner, x, y, prev_x, prev_y, vx, vy, rot, scale, flip, frame, life, atk, atk_b, fixed, gore);
        f.attack_type.resize(cap, String::new());
        f.elemental.resize(cap, String::new());
        f.def.resize(cap, Def::None);
        self.fx_cap = cap;
    }

    fn fx_kind(&self, i: usize) -> &FxKind {
        &self.setup.fx_kinds[self.fx.kind[i] as usize]
    }

    fn fx_add(&mut self, symbol: &str, mode: u8, x: f64, y: f64, src: &Source, def: Def) -> i32 {
        let Some(&k) = self.fx_index.get(symbol) else { return -1 };
        if self.fx_count == self.fx_cap {
            self.fx_grow(self.fx_count + 1);
        }
        let i = self.fx_count;
        self.fx_count += 1;
        let f = &mut self.fx;
        f.kind[i] = k as u16;
        f.mode[i] = mode;
        f.team[i] = src.team;
        f.owner[i] = src.owner;
        f.x[i] = x as f32;
        f.prev_x[i] = x as f32;
        f.y[i] = y as f32;
        f.prev_y[i] = y as f32;
        f.vx[i] = 0.0;
        f.vy[i] = 0.0;
        f.rot[i] = 0.0;
        f.scale[i] = 1.0;
        f.flip[i] = 1;
        f.frame[i] = 0.0;
        f.life[i] = 0.0;
        f.atk[i] = src.atk as f32;
        f.atk_b[i] = src.atk_b as f32;
        f.fixed[i] = src.fixed as u8;
        f.gore[i] = 0;
        f.attack_type[i] = src.attack_type.clone();
        f.elemental[i] = src.elemental.clone();
        f.def[i] = def;
        i as i32
    }

    fn fx_remove(&mut self, i: usize) {
        self.fx_count -= 1;
        let j = self.fx_count;
        if i == j {
            return;
        }
        let f = &mut self.fx;
        macro_rules! mv { ($($a:ident),*) => { $( f.$a[i] = f.$a[j].clone(); )* }; }
        mv!(
            kind,
            mode,
            team,
            owner,
            x,
            y,
            prev_x,
            prev_y,
            vx,
            vy,
            rot,
            scale,
            flip,
            frame,
            life,
            atk,
            atk_b,
            fixed,
            gore,
            attack_type,
            elemental,
            def
        );
    }

    fn unit_source(&self, u: usize) -> Source {
        let t = self.kind_of(u);
        Source {
            team: self.u.team[u],
            owner: u as i32,
            atk: self.attack_of(u),
            atk_b: t.attack_building,
            attack_type: t.attack_type.clone(),
            elemental: t.elemental.clone(),
            fixed: false,
        }
    }

    /// castArrow.
    fn fx_shoot(&mut self, u: usize, ammo_name: &str, dy: f64, speed: f64, aimed: bool) {
        let ammo_key = if self.setup.ammo.contains_key(ammo_name) {
            ammo_name.to_string()
        } else {
            "ARROW".to_string()
        };
        let ammo = self.setup.ammo[&ammo_key].clone();
        let x = self.u.x[u] as f64;
        let y = self.u.y[u] as f64 + dy * self.u.scale[u] as f64;
        let mut tx = x + self.u.dir[u] as f64 * 100.0;
        let mut ty = y - 10.0;
        if aimed {
            let t = self.target_in_reach(u);
            if t >= 0 {
                let t = t as usize;
                tx = self.u.x[t] as f64;
                ty = self.u.y[t] as f64 - self.body_height(t) * 0.5;
            }
        }
        let mut src = self.unit_source(u);
        if !ammo.elemental.is_empty() {
            src.elemental = ammo.elemental.clone();
        }
        let mode = if ammo.bomb { M_BOMB } else { M_PROJECTILE };
        let i = self.fx_add(&ammo.symbol, mode, x, y, &src, Def::Ammo(ammo_key));
        if i < 0 {
            return;
        }
        let i = i as usize;
        let (dx, dyy) = (tx - x, ty - y);
        let sp = speed + (dx / 20.0).abs();
        let a = atan2(dyy, dx);
        self.fx.vx[i] = (cos(a) * sp) as f32;
        self.fx.vy[i] = (sin(a) * sp) as f32;
    }

    /// castMagic.
    fn fx_magic(&mut self, u: usize) {
        let el = self.kind_of(u).elemental.clone();
        let key = if self.setup.magic.contains_key(&el) {
            el
        } else {
            "dark".to_string()
        };
        let m = self.setup.magic[&key].clone();
        let mut x = self.u.x[u] as f64;
        if !m.at_caster {
            let target = self.target_in_reach(u);
            x = if target >= 0 {
                self.u.x[target as usize] as f64
            } else {
                x + self.u.dir[u] as f64 * 250.0
            };
        }
        let src = self.unit_source(u);
        let y = self.u.y[u] as f64;
        let i = self.fx_add(&m.symbol, M_ANIM, x, y, &src, Def::Magic(key));
        if i >= 0 {
            self.fx.flip[i as usize] = -self.u.dir[u];
        }
        for (n, v) in m.cast.iter().flatten() {
            self.sound(n, *v, x);
        }
    }

    fn fx_visual(&mut self, name: &str, x: f64, y: f64, dir: f64, scale: f64) {
        let Some(symbol) = self.setup.hit_fx.get(name).cloned() else {
            return;
        };
        let i = self.fx_add(&symbol, M_VISUAL, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            self.fx.flip[i as usize] = (-dir) as i8;
            self.fx.scale[i as usize] = scale as f32;
        }
    }

    fn blood_symbol(&self, color: &str, n: usize) -> Option<String> {
        self.setup.blood.get(color).map(|b| b[n].clone())
    }

    fn fx_blood(&mut self, color: &str, kind: usize, x: f64, y: f64, dir: f64) {
        let Some(sym) = self.blood_symbol(color, kind - 1) else { return };
        if !self.fx_index.contains_key(&sym) {
            return;
        }
        let i = self.fx_add(&sym, M_VISUAL, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            let i = i as usize;
            self.fx.flip[i] = (-dir) as i8;
            self.fx.scale[i] = (0.8 + self.random.next() * 0.4) as f32;
            self.fx.gore[i] = 1;
        }
    }

    fn fx_body_break(&mut self, parts: &[String], x: f64, floor_y: f64, mid_y: f64, flying: bool) {
        let src = Source::fixed(0, 0.0, "");
        if !flying && self.fx_index.contains_key("blood_explode_mc") {
            let i = self.fx_add("blood_explode_mc", M_VISUAL, x, mid_y, &src, Def::None);
            self.fx.gore[i as usize] = 1;
        }
        for sym in parts {
            if !self.fx_index.contains_key(sym) {
                continue;
            }
            let i = self.fx_add(sym, M_PART, x, floor_y, &src, Def::None) as usize;
            self.fx.gore[i] = 1;
            self.fx.vx[i] = (-2.0 + self.random.next() * 4.0) as f32;
            self.fx.vy[i] = (-(6.0 + self.random.next() * 3.0)) as f32;
            self.fx.life[i] = (((20.0 + self.random.next() * 10.0) * std::f64::consts::PI) / 180.0) as f32;
        }
    }

    fn fx_blood_splat(&mut self, color: &str, x: f64, y: f64) {
        let Some(sym) = self.blood_symbol(color, 2) else { return };
        if !self.fx_index.contains_key(&sym) || self.decals >= MAX_DECALS {
            return;
        }
        self.decals += 1;
        let i = self.fx_add(&sym, M_DECAL, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            let i = i as usize;
            self.fx.life[i] = (100.0 + self.random.next() * 100.0) as f32;
            self.fx.gore[i] = 1;
        }
    }

    /// summonSpell.
    fn fx_cast(&mut self, name: &str, x: f64, team: u8) -> bool {
        let Some(s) = self.setup.spells.get(name).cloned() else {
            return false;
        };
        let src = Source::fixed(team, s.damage, &s.elemental);
        let def = || Def::Spell(name.to_string());
        if s.kind == "firstaid" {
            let h = self.hero;
            if h < 0 || !self.is_alive_unit(h) {
                return false;
            }
            let hx = self.u.x[h as usize] as f64;
            return self.fx_add(&s.symbol, M_ANIM, hx, 0.0, &src, def()) >= 0;
        }
        for (n, v) in s.cast.iter().flatten() {
            self.sound(n, *v, x);
        }
        if s.kind == "build" {
            return self.build(s.building.as_deref().unwrap_or(""), x);
        }
        if s.kind == "arrows" {
            for _ in 0..=50 {
                let tx = x - 50.0 + self.random.next() * 100.0;
                let y = -320.0 - 50.0 - self.random.next() * 100.0;
                let i = self.fx_add(&s.symbol, M_RAIN, tx - 100.0 - 320.0, y, &src, def());
                if i < 0 {
                    return false;
                }
                let i = i as usize;
                self.fx.vx[i] = (10.0 + self.random.next() * 10.0) as f32;
                self.fx.vy[i] = (10.0 + self.random.next() * 10.0) as f32;
                self.fx.life[i] = ((20.0 + self.random.next() * 20.0) * 24.0) as f32;
            }
            return true;
        }
        for p in &s.parts {
            if s.kind == "meteor" {
                let px = x + p.dx;
                let sx = px - 300.0 + self.random.next() * 600.0;
                let sy = -320.0 - 200.0;
                let i = self.fx_add(&s.symbol, M_METEOR, sx, sy, &src, def());
                if i < 0 {
                    return false;
                }
                let i = i as usize;
                let a = atan2(0.0 - sy, px - sx);
                let sp = 10.0 + self.random.next() * 20.0;
                self.fx.vx[i] = (cos(a) * sp) as f32;
                self.fx.vy[i] = (sin(a) * sp) as f32;
                self.fx.frame[i] = (-p.delay) as f32;
                continue;
            }
            let mode = if s.kind == "tornado" { M_TORNADO } else { M_ANIM };
            let i = self.fx_add(&s.symbol, mode, x + p.dx, 0.0, &src, def());
            if i < 0 {
                return false;
            }
            let i = i as usize;
            self.fx.scale[i] = p.scale as f32;
            self.fx.frame[i] = (-p.delay) as f32;
            if s.kind == "tornado" {
                self.fx.vx[i] = 4.0;
                self.fx.life[i] = 120.0;
            }
        }
        true
    }

    /// Effects.step.
    fn fx_step(&mut self) {
        let mut i: isize = 0;
        while (i as usize) < self.fx_count {
            if self.fx_step_one(i as usize) {
                i -= 1; // l'effet a été retiré : le dernier a pris sa place
            }
            i += 1;
        }
    }

    /// Un effet ; renvoie true s'il a été retiré (remove(i--) en TypeScript).
    fn fx_step_one(&mut self, i: usize) -> bool {
        let f = &mut self.fx;
        f.prev_x[i] = f.x[i];
        f.prev_y[i] = f.y[i];
        let (all_len, boom_start) = {
            let k = &self.setup.fx_kinds[f.kind[i] as usize];
            (k.all.length, k.boom.map(|b| b.start))
        };
        let before = f.frame[i] as f64;
        let mode = f.mode[i];
        if before < 0.0 {
            f.frame[i] = (before + FF) as f32;
            if f.frame[i] >= 0.0 {
                f.frame[i] = 0.0;
            }
            f.prev_x[i] = f.x[i];
            return false;
        }
        let fr = |v: f32, by: f64| (v as f64 * by) as f32;
        let add = |v: f32, by: f64| (v as f64 + by) as f32;

        if mode == M_PART {
            if f.y[i] as f64 > PART_FLOOR {
                self.fx_remove(i);
                return true;
            }
            f.vx[i] = fr(f.vx[i], DRAG_98);
            f.vy[i] = add(f.vy[i], 0.3 * FF);
            f.life[i] = fr(f.life[i], DRAG_98);
            f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
            f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
            f.rot[i] = add(f.rot[i], f.life[i] as f64 * FF);
            return false;
        }
        if mode == M_DECAL {
            f.life[i] = add(f.life[i], -FF);
            if f.life[i] <= 0.0 {
                self.decals -= 1;
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == M_PROJECTILE {
            let Def::Ammo(key) = f.def[i].clone() else { return false };
            let ammo = self.setup.ammo[&key].clone();
            let (x, y) = (f.x[i] as f64, f.y[i] as f64);
            if y > 0.0 || x < -300.0 || x > self.setup.length + 300.0 {
                self.fx_remove(i);
                return true;
            }
            f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
            f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
            f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
            f.vx[i] = fr(f.vx[i], DRAG_98);
            f.vy[i] = add(f.vy[i], ammo.gravity * FF);
            let n = self.fx_hit_test(i, ammo.hit.max_targets, false);
            if n > 0 {
                let targets = self.fx_buf[..n].to_vec();
                for u in targets {
                    self.fx_apply_hit(i, u, &ammo.hit);
                }
                for (sn, v) in ammo.sound.iter().flatten() {
                    self.sound(sn, *v, self.fx.x[i] as f64);
                }
                let name = if ammo.symbol == "stone_mc" {
                    "strikeEffect"
                } else {
                    "pierceEffect"
                };
                let (x, y, dir) = (self.fx.x[i] as f64, self.fx.y[i] as f64, sign_or(self.fx.vx[i] as f64, 1.0));
                self.fx_visual(name, x, y, dir, 1.0);
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == M_BOMB {
            let Def::Ammo(key) = f.def[i].clone() else { return false };
            let ammo = self.setup.ammo[&key].clone();
            if f.life[i] == 0.0 {
                if f.y[i] >= 0.0 {
                    f.life[i] = 1.0;
                    f.y[i] = 0.0;
                    f.rot[i] = 0.0;
                    f.frame[i] = boom_start.unwrap_or(0.0) as f32;
                    return false;
                }
                f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
                f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
                f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
                f.vx[i] = fr(f.vx[i], DRAG_98);
                f.vy[i] = add(f.vy[i], ammo.gravity * FF);
                f.frame[i] = ((f.frame[i] as f64 + FF) % boom_start.unwrap_or(1.0)) as f32;
                return false;
            }
            f.frame[i] = add(f.frame[i], FF);
            let hf = ammo.hit_frame.unwrap_or(12.0) - 1.0;
            if before < hf && f.frame[i] as f64 >= hf {
                for (sn, v) in ammo.sound.iter().flatten() {
                    self.sound(sn, *v, self.fx.x[i] as f64);
                }
                let n = self.fx_hit_test(i, ammo.hit.max_targets, false);
                let targets = self.fx_buf[..n].to_vec();
                for u in targets {
                    self.fx_apply_hit(i, u, &ammo.hit);
                }
            }
            if self.fx.frame[i] as f64 >= all_len {
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == M_RAIN {
            if (f.y[i] as f64) > -20.0 {
                f.life[i] = add(f.life[i], -FF);
                if f.life[i] <= 0.0 {
                    self.fx_remove(i);
                    return true;
                }
                return false;
            }
            f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
            f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
            f.vx[i] = fr(f.vx[i], DRAG_98);
            f.vy[i] = fr(f.vy[i], DRAG_98);
            f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
            let Def::Spell(key) = f.def[i].clone() else { return false };
            let hit = self.setup.spells[&key].hit.clone();
            let n = self.fx_hit_test(i, 1, false);
            if n > 0 {
                let u = self.fx_buf[0];
                self.fx_apply_hit(i, u, &hit);
                self.fx_remove(i);
                return true;
            }
            if (self.fx.y[i] as f64) > -20.0 {
                self.fx.life[i] = (50.0 + self.random.next() * 50.0) as f32;
            }
            return false;
        }
        if mode == M_METEOR {
            let boom = boom_start.unwrap_or(6.0);
            if (f.frame[i] as f64) < boom {
                if (f.y[i] as f64) > -20.0 {
                    f.frame[i] = boom as f32;
                    f.rot[i] = 0.0;
                } else {
                    f.vx[i] = fr(f.vx[i], DRAG_98);
                    f.vy[i] = fr(f.vy[i], DRAG_98);
                    f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
                    f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
                    f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
                    f.frame[i] = ((f.frame[i] as f64 + FF) % boom) as f32;
                    return false;
                }
            }
        }
        if mode == M_TORNADO {
            if f.frame[i] as f64 >= 18.0 {
                f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
                f.vx[i] = fr(f.vx[i], DRAG_98);
            }
            f.life[i] = add(f.life[i], -FF);
            let boom = boom_start.unwrap_or(all_len);
            if f.life[i] > 0.0 && f.frame[i] as f64 + FF >= boom {
                f.frame[i] = 18.0;
            }
        }
        // Animations (magie, sorts, impacts) : coups aux images prévues
        f.frame[i] = add(f.frame[i], FF);
        match f.def[i].clone() {
            Def::Magic(key) => {
                let m = self.setup.magic[&key].clone();
                for h in &m.hits {
                    for &fr in &h.frames {
                        if before < fr - 1.0 && self.fx.frame[i] as f64 >= fr - 1.0 {
                            let n = self.fx_hit_test(i, h.hit.max_targets, false);
                            let targets = self.fx_buf[..n].to_vec();
                            for u in targets {
                                self.fx_apply_hit(i, u, &h.hit);
                            }
                            if n > 0 {
                                for (sn, v) in m.sound.iter().flatten() {
                                    self.sound(sn, *v, self.fx.x[i] as f64);
                                }
                            }
                        }
                    }
                }
            }
            Def::Spell(key) => {
                let frames = self.setup.spells[&key].frames.clone();
                for fr in frames {
                    if before < fr - 1.0 && self.fx.frame[i] as f64 >= fr - 1.0 {
                        self.fx_spell_event(i, &key);
                    }
                }
            }
            _ => {}
        }
        if self.fx.frame[i] as f64 >= all_len {
            self.fx_remove(i);
            return true;
        }
        false
    }

    fn fx_spell_event(&mut self, i: usize, key: &str) {
        let s = self.setup.spells[key].clone();
        if s.kind == "firstaid" {
            let h = self.hero;
            let amount = if h >= 0 { self.u.max_hp[h as usize] as f64 * 0.6 } else { f64::NAN };
            self.heal(h, amount);
            return;
        }
        let ally = matches!(s.kind.as_str(), "heal" | "rage" | "shield" | "regen");
        let n = self.fx_hit_test(i, 11, ally);
        if n > 0 && !ally {
            for (sn, v) in s.sound.iter().flatten() {
                self.sound(sn, *v, self.fx.x[i] as f64);
            }
        }
        let targets = self.fx_buf[..n].to_vec();
        for u in targets {
            match s.kind.as_str() {
                "heal" => self.heal(u as i32, s.damage),
                "rage" | "shield" | "regen" => self.set_buff(u, &s.kind),
                _ => self.fx_apply_hit(i, u, &s.hit),
            }
        }
    }

    /// Unités touchées par la zone de frappe de l'effet i (dans `fx_buf`).
    fn fx_hit_test(&mut self, i: usize, max: usize, allies: bool) -> usize {
        let k = self.fx_kind(i);
        let fi = ((self.fx.frame[i] as f64).floor().max(0.0) as usize).min(k.frames.saturating_sub(1));
        let Some(area) = k.hit_boxes.get(fi).copied().flatten().or(k.reach) else {
            return 0;
        };
        let (s, fl) = (self.fx.scale[i] as f64, self.fx.flip[i]);
        let (mut x0, mut x1) = (area[0] * s, area[2] * s);
        let (y0, y1) = (area[1] * s, area[3] * s);
        if fl < 0 {
            let t = x0;
            x0 = -x1;
            x1 = -t;
        }
        let (mut bx0, mut bx1, mut by0, mut by1) = (x0, x1, y0, y1);
        let r = self.fx.rot[i] as f64;
        if r != 0.0 {
            let (c, sn) = (cos(r), sin(r));
            let xs = [x0, x1, x0, x1];
            let ys = [y0, y0, y1, y1];
            bx0 = f64::INFINITY;
            by0 = f64::INFINITY;
            bx1 = f64::NEG_INFINITY;
            by1 = f64::NEG_INFINITY;
            for q in 0..4 {
                let px = xs[q] * c - ys[q] * sn;
                let py = xs[q] * sn + ys[q] * c;
                bx0 = bx0.min(px);
                bx1 = bx1.max(px);
                by0 = by0.min(py);
                by1 = by1.max(py);
            }
        }
        let team = if allies {
            self.fx.team[i] as usize
        } else {
            1 - self.fx.team[i] as usize
        };
        let (x, y) = (self.fx.x[i] as f64, self.fx.y[i] as f64);
        let mut out = std::mem::take(&mut self.fx_buf);
        let n = self.units_in_rect(team, x + bx0, y + by0, x + bx1, y + by1, max, &mut out);
        self.fx_buf = out;
        n
    }

    fn fx_apply_hit(&mut self, i: usize, u: usize, h: &HitParams) {
        let f = &self.fx;
        let dir = sign_or(f.vx[i] as f64, if f.flip[i] != 0 { -(f.flip[i] as f64) } else { 1.0 });
        let (atk, elemental) = (f.atk[i] as f64, f.elemental[i].clone());
        if f.fixed[i] != 0 {
            self.hit_fixed(u, atk * h.mult, &h.effect, &elemental, h.impact, h.push, h.fatality);
        } else {
            let (team, attack_type, atk_b) = (f.team[i], f.attack_type[i].clone(), f.atk_b[i] as f64);
            self.hit_by(team, atk, &attack_type, &elemental, dir, u, h, atk_b);
        }
    }
}

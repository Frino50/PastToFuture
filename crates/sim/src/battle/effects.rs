//! Les effets : projectiles, magies, sorts, impacts, sang et débris, à chaque pas.

use super::*;

/// Ce qui définit un effet : un projectile, une magie ou un sort (rang dans sa table).
#[derive(Clone, Copy)]
pub enum Def {
    None,
    Ammo(usize),
    Magic(usize),
    Spell(usize),
}

/// Tableaux des effets, un par propriété (de taille `capacity`) ; en lecture pour le rendu
/// (`Battle::effects`).
#[derive(Default)]
pub struct Effects {
    pub kind: Vec<u16>,
    pub mode: Vec<Mode>,
    pub team: Vec<u8>,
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
    pub attack_type: Vec<AttackType>,
    pub elemental: Vec<Element>,
    pub def: Vec<Def>,
    /// images de vol d'une bombe qui éclate (`Burst::fuse`)
    pub age: Vec<f32>,
}

/// Paramètres de dégâts d'un effet.
pub(super) struct Source {
    pub(super) team: u8,
    pub(super) atk: f64,
    pub(super) atk_b: f64,
    pub(super) attack_type: AttackType,
    pub(super) elemental: Element,
    pub(super) fixed: bool,
}

impl Source {
    pub(super) fn fixed(team: u8, atk: f64, elemental: Element) -> Self {
        Self {
            team,
            atk,
            atk_b: 0.0,
            attack_type: AttackType::None,
            elemental,
            fixed: true,
        }
    }
}

impl Battle {
    pub(super) fn fx_grow(&mut self, n: usize) {
        let mut cap = self.fx_cap.max(256);
        while cap < n {
            cap *= 2;
        }
        let f = &mut self.fx;
        grow_all!(f, cap; kind, mode, team, x, y, prev_x, prev_y, vx, vy, rot, scale, flip, frame, life, atk, atk_b, fixed, gore, age);
        f.attack_type.resize(cap, AttackType::None);
        f.elemental.resize(cap, Element::None);
        f.def.resize(cap, Def::None);
        self.fx_cap = cap;
    }

    pub(super) fn fx_kind(&self, i: usize) -> &FxKind {
        &self.setup.fx_kinds[self.fx.kind[i] as usize]
    }

    pub(super) fn fx_add(&mut self, symbol: &str, mode: Mode, x: f64, y: f64, src: &Source, def: Def) -> Option<usize> {
        let &k = self.fx_index.get(symbol)?;
        if self.fx_count == self.fx_cap {
            self.fx_grow(self.fx_count + 1);
        }
        let i = self.fx_count;
        self.fx_count += 1;
        let f = &mut self.fx;
        f.kind[i] = k as u16;
        f.mode[i] = mode;
        f.team[i] = src.team;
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
        f.age[i] = 0.0;
        f.attack_type[i] = src.attack_type;
        f.elemental[i] = src.elemental;
        f.def[i] = def;
        Some(i)
    }

    pub(super) fn fx_remove(&mut self, i: usize) {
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
            def,
            age
        );
    }

    pub(super) fn unit_source(&self, u: usize) -> Source {
        let t = self.kind_of(u);
        Source {
            team: self.u.team[u],
            atk: self.attack_of(u),
            atk_b: t.attack_building,
            attack_type: t.attack_type,
            elemental: t.elemental,
            fixed: false,
        }
    }

    /// castArrow ; `lift` : tir en cloche (voir `ShotData::lift`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fx_shoot(&mut self, u: usize, ammo: usize, dx: f64, dy: f64, speed: f64, aimed: bool, lift: Option<f64>) {
        let a = &self.setup.ammo[ammo];
        let (symbol, element, bomb) = (a.symbol.clone(), a.element, a.bomb.is_some());
        let x = self.u.x[u] as f64 + self.u.dir[u] as f64 * dx * self.u.scale[u] as f64;
        let y = self.u.y[u] as f64 + dy * self.u.scale[u] as f64;
        let mut tx = x + self.u.dir[u] as f64 * 100.0;
        let mut ty = y - 10.0;
        if aimed {
            if let Some(t) = self.target_in_reach(u) {
                tx = self.u.x[t] as f64;
                ty = self.u.y[t] as f64 - self.body_height(t) * 0.5;
            }
        }
        let mut src = self.unit_source(u);
        if element != Element::None {
            src.elemental = element;
        }
        let mode = if bomb { Mode::Bomb } else { Mode::Projectile };
        let Some(i) = self.fx_add(&symbol, mode, x, y, &src, Def::Ammo(ammo)) else {
            return;
        };
        if let Some(vy) = lift {
            self.fx.vx[i] = (self.u.dir[u] as f64 * speed) as f32;
            self.fx.vy[i] = vy as f32;
            return;
        }
        let (dx, dyy) = (tx - x, ty - y);
        let sp = speed + (dx / 20.0).abs();
        let a = atan2(dyy, dx);
        self.fx.vx[i] = (cos(a) * sp) as f32;
        self.fx.vy[i] = (sin(a) * sp) as f32;
    }

    /// castMagic : la magie de l'élément de l'unité (sinon celle des ténèbres).
    pub(super) fn fx_magic(&mut self, u: usize) {
        let Some(key) = self.kind_of(u).magic else { return };
        let m = &self.setup.magic[key];
        let (symbol, at_caster, cast) = (m.symbol.clone(), m.at_caster, m.cast.clone());
        let mut x = self.u.x[u] as f64;
        if !at_caster {
            x = match self.target_in_reach(u) {
                Some(t) => self.u.x[t] as f64,
                None => x + self.u.dir[u] as f64 * 250.0,
            };
        }
        let src = self.unit_source(u);
        let y = self.u.y[u] as f64;
        if let Some(i) = self.fx_add(&symbol, Mode::Anim, x, y, &src, Def::Magic(key)) {
            self.fx.flip[i] = -self.u.dir[u];
        }
        self.play(&cast, x);
    }

    pub(super) fn fx_visual(&mut self, mark: HitMark, x: f64, y: f64, dir: f64, scale: f64) {
        if let Some(i) = self.fx_add(mark.symbol(), Mode::Visual, x, y, &Source::fixed(0, 0.0, Element::None), Def::None) {
            self.fx.flip[i] = (-dir) as i8;
            self.fx.scale[i] = scale as f32;
        }
    }

    /// Giclée (1), grande giclée (2) ou flaque (3) d'une couleur de sang.
    pub(super) fn fx_blood(&mut self, blood: usize, kind: usize, x: f64, y: f64, dir: f64) {
        let sym = self.setup.blood[blood][kind - 1].clone();
        if !self.fx_index.contains_key(&sym) {
            return;
        }
        if let Some(i) = self.fx_add(&sym, Mode::Visual, x, y, &Source::fixed(0, 0.0, Element::None), Def::None) {
            self.fx.flip[i] = (-dir) as i8;
            self.fx.scale[i] = (0.8 + self.random.next_f64() * 0.4) as f32;
            self.fx.gore[i] = 1;
        }
    }

    pub(super) fn fx_body_break(&mut self, parts: &[String], x: f64, floor_y: f64, mid_y: f64, flying: bool) {
        let src = Source::fixed(0, 0.0, Element::None);
        if !flying && self.fx_index.contains_key("blood_explode_mc") {
            if let Some(i) = self.fx_add("blood_explode_mc", Mode::Visual, x, mid_y, &src, Def::None) {
                self.fx.gore[i] = 1;
            }
        }
        for sym in parts {
            let Some(i) = self.fx_add(sym, Mode::Part, x, floor_y, &src, Def::None) else {
                continue;
            };
            self.fx.gore[i] = 1;
            self.fx.vx[i] = (-2.0 + self.random.next_f64() * 4.0) as f32;
            self.fx.vy[i] = (-(6.0 + self.random.next_f64() * 3.0)) as f32;
            self.fx.life[i] = (((20.0 + self.random.next_f64() * 10.0) * std::f64::consts::PI) / 180.0) as f32;
        }
    }

    pub(super) fn fx_blood_splat(&mut self, blood: usize, x: f64, y: f64) {
        let sym = self.setup.blood[blood][2].clone();
        if !self.fx_index.contains_key(&sym) || self.decals >= MAX_DECALS {
            return;
        }
        self.decals += 1;
        if let Some(i) = self.fx_add(&sym, Mode::Decal, x, y, &Source::fixed(0, 0.0, Element::None), Def::None) {
            self.fx.life[i] = (100.0 + self.random.next_f64() * 100.0) as f32;
            self.fx.gore[i] = 1;
        }
    }

    /// summonSpell.
    pub(super) fn fx_cast(&mut self, name: &str, x: f64, team: u8) -> bool {
        let Some(key) = self.setup.spells.index(name) else {
            return false;
        };
        let s = self.setup.spells[key].clone();
        let src = Source::fixed(team, s.power, s.element);
        let def = || Def::Spell(key);
        if s.kind == SpellKind::Firstaid {
            let Some(h) = self.hero_alive() else {
                return false;
            };
            let hx = self.u.x[h] as f64;
            return self.fx_add(&s.symbol, Mode::Anim, hx, 0.0, &src, def()).is_some();
        }
        self.play(&s.cast, x);
        if s.kind == SpellKind::Build {
            return self.build(s.building.as_deref().unwrap_or(""), x);
        }
        if s.kind == SpellKind::Arrows {
            for _ in 0..=50 {
                let tx = x - 50.0 + self.random.next_f64() * 100.0;
                let y = -320.0 - 50.0 - self.random.next_f64() * 100.0;
                let Some(i) = self.fx_add(&s.symbol, Mode::Rain, tx - 100.0 - 320.0, y, &src, def()) else {
                    return false;
                };
                self.fx.vx[i] = (10.0 + self.random.next_f64() * 10.0) as f32;
                self.fx.vy[i] = (10.0 + self.random.next_f64() * 10.0) as f32;
                self.fx.life[i] = ((20.0 + self.random.next_f64() * 20.0) * 24.0) as f32;
            }
            return true;
        }
        for p in &s.parts {
            if s.kind == SpellKind::Meteor {
                let px = x + p.dx;
                let sx = px - 300.0 + self.random.next_f64() * 600.0;
                let sy = -320.0 - 200.0;
                let Some(i) = self.fx_add(&s.symbol, Mode::Meteor, sx, sy, &src, def()) else {
                    return false;
                };
                let a = atan2(0.0 - sy, px - sx);
                let sp = 10.0 + self.random.next_f64() * 20.0;
                self.fx.vx[i] = (cos(a) * sp) as f32;
                self.fx.vy[i] = (sin(a) * sp) as f32;
                self.fx.frame[i] = (-p.delay) as f32;
                continue;
            }
            let mode = if s.kind == SpellKind::Tornado { Mode::Tornado } else { Mode::Anim };
            let Some(i) = self.fx_add(&s.symbol, mode, x + p.dx, 0.0, &src, def()) else {
                return false;
            };
            self.fx.scale[i] = p.scale as f32;
            self.fx.frame[i] = (-p.delay) as f32;
            if s.kind == SpellKind::Tornado {
                self.fx.vx[i] = 4.0;
                self.fx.life[i] = 120.0;
            }
        }
        true
    }

    /// Un pas pour tous les effets.
    /// Éclatement de la bombe `i` (SpikeBall.shootNeedle) : ses projectiles en étoile, avec ses
    /// dégâts et son camp.
    fn fx_burst(&mut self, i: usize, key: usize) {
        let Some(b) = self.setup.ammo[key].burst.clone() else { return };
        let Some(needle) = self.setup.ammo.index(&b.ammo) else { return };
        let symbol = self.setup.ammo[needle].symbol.clone();
        let f = &self.fx;
        let src = Source {
            team: f.team[i],
            atk: f.atk[i] as f64,
            atk_b: f.atk_b[i] as f64,
            attack_type: f.attack_type[i],
            elemental: f.elemental[i],
            fixed: f.fixed[i] != 0,
        };
        let (x, y) = (f.x[i] as f64, f.y[i] as f64);
        for k in 1..=b.count {
            let a = (k as f64 * b.step).to_radians();
            let sp = b.speed + self.random.next_f64() * b.speed_random;
            let Some(j) = self.fx_add(&symbol, Mode::Projectile, x, y, &src, Def::Ammo(needle)) else {
                return;
            };
            self.fx.vx[j] = (cos(a) * sp) as f32;
            self.fx.vy[j] = (sin(a) * sp) as f32;
            self.fx.rot[j] = a as f32;
        }
    }

    pub(super) fn fx_step(&mut self) {
        let mut i: isize = 0;
        while (i as usize) < self.fx_count {
            if self.fx_step_one(i as usize) {
                i -= 1; // l'effet a été retiré : le dernier a pris sa place
            }
            i += 1;
        }
    }

    /// Un effet ; renvoie true s'il a été retiré.
    pub(super) fn fx_step_one(&mut self, i: usize) -> bool {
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

        if mode == Mode::Part {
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
        if mode == Mode::Decal {
            f.life[i] = add(f.life[i], -FF);
            if f.life[i] <= 0.0 {
                self.decals -= 1;
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == Mode::Projectile {
            let Def::Ammo(key) = f.def[i] else { return false };
            let ammo = &self.setup.ammo[key];
            let (gravity, hit, pierce, stick, ceiling) = (ammo.gravity, ammo.hit, ammo.pierce, ammo.stick, ammo.ceiling);
            let (x, y) = (f.x[i] as f64, f.y[i] as f64);
            if y > 0.0 {
                // aiguille : plantée au sol, un peu de travers, puis effacée comme une tache
                if let Some(frames) = stick.filter(|_| self.decals < MAX_DECALS) {
                    let tilt = (self.random.next_f64() - 0.5) * std::f64::consts::FRAC_PI_3;
                    let f = &mut self.fx;
                    f.rot[i] = (atan2(f.vy[i] as f64, f.vx[i] as f64) + tilt) as f32;
                    f.y[i] = 0.0;
                    f.prev_y[i] = 0.0;
                    f.mode[i] = Mode::Decal;
                    f.life[i] = frames as f32;
                    self.decals += 1;
                    return false;
                }
                self.fx_remove(i);
                return true;
            }
            if x < -300.0 || x > self.setup.length + 300.0 || ceiling.is_some_and(|c| y < c) {
                self.fx_remove(i);
                return true;
            }
            f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
            f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
            f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
            f.vx[i] = fr(f.vx[i], DRAG_98);
            f.vy[i] = add(f.vy[i], gravity * FF);
            // projectile qui perce : `life` = images avant de pouvoir toucher à nouveau, `gore` =
            // touches déjà portées
            if f.life[i] > 0.0 {
                f.life[i] = add(f.life[i], -FF).max(0.0);
                if f.life[i] > 0.0 {
                    return false;
                }
            }
            let n = self.fx_hit_test(i, hit.max_targets, false);
            if n > 0 {
                let targets = self.fx_buf[..n].to_vec();
                for u in targets {
                    self.fx_apply_hit(i, u, &hit);
                }
                let (sounds, mark) = (self.setup.ammo[key].sounds.clone(), self.setup.ammo[key].mark);
                self.play(&sounds, self.fx.x[i] as f64);
                let (x, y, dir) = (self.fx.x[i] as f64, self.fx.y[i] as f64, sign_or(self.fx.vx[i] as f64, 1.0));
                self.fx_visual(mark, x, y, dir, 1.0);
                if let Some(p) = pierce {
                    self.fx.gore[i] += 1;
                    if self.fx.gore[i] < p.hits {
                        self.fx.life[i] = p.every as f32;
                        return false;
                    }
                }
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == Mode::Bomb {
            let Def::Ammo(key) = f.def[i] else { return false };
            let ammo = &self.setup.ammo[key];
            let (gravity, hit, hit_frame) = (ammo.gravity, ammo.hit, ammo.bomb.unwrap_or(12.0));
            let fuse = ammo.burst.as_ref().map(|b| b.fuse);
            if f.life[i] == 0.0 {
                let landed = f.y[i] >= 0.0;
                f.age[i] = add(f.age[i], FF);
                if landed || fuse.is_some_and(|t| f.age[i] as f64 >= t) {
                    f.life[i] = 1.0;
                    if landed {
                        f.y[i] = 0.0;
                    }
                    f.rot[i] = 0.0;
                    f.frame[i] = boom_start.unwrap_or(0.0) as f32;
                    return false;
                }
                f.rot[i] = atan2(f.vy[i] as f64, f.vx[i] as f64) as f32;
                f.x[i] = add(f.x[i], f.vx[i] as f64 * FF);
                f.y[i] = add(f.y[i], f.vy[i] as f64 * FF);
                f.vx[i] = fr(f.vx[i], DRAG_98);
                f.vy[i] = add(f.vy[i], gravity * FF);
                f.frame[i] = ((f.frame[i] as f64 + FF) % boom_start.unwrap_or(1.0)) as f32;
                return false;
            }
            f.frame[i] = add(f.frame[i], FF);
            let hf = hit_frame - 1.0;
            if before < hf && f.frame[i] as f64 >= hf {
                let sounds = self.setup.ammo[key].sounds.clone();
                self.play(&sounds, self.fx.x[i] as f64);
                if self.setup.ammo[key].burst.is_some() {
                    self.fx_burst(i, key);
                } else {
                    let n = self.fx_hit_test(i, hit.max_targets, false);
                    let targets = self.fx_buf[..n].to_vec();
                    for u in targets {
                        self.fx_apply_hit(i, u, &hit);
                    }
                }
            }
            if self.fx.frame[i] as f64 >= all_len {
                self.fx_remove(i);
                return true;
            }
            return false;
        }
        if mode == Mode::Rain {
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
            let Def::Spell(key) = f.def[i] else { return false };
            let hit = self.setup.spells[key].hit;
            let n = self.fx_hit_test(i, 1, false);
            if n > 0 {
                let u = self.fx_buf[0];
                self.fx_apply_hit(i, u, &hit);
                self.fx_remove(i);
                return true;
            }
            if (self.fx.y[i] as f64) > -20.0 {
                self.fx.life[i] = (50.0 + self.random.next_f64() * 50.0) as f32;
            }
            return false;
        }
        if mode == Mode::Meteor {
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
        if mode == Mode::Tornado {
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
        let now = f.frame[i] as f64;
        let reached = |frames: &[f64]| frames.iter().filter(|&&fr| before < fr - 1.0 && now >= fr - 1.0).count();
        match f.def[i] {
            Def::Magic(key) => {
                // coups de la magie dont l'image est atteinte pendant ce pas
                let hits: Vec<HitParams> = self.setup.magic[key]
                    .hits
                    .iter()
                    .flat_map(|h| std::iter::repeat_n(h.hit, reached(&h.frames)))
                    .collect();
                for hit in hits {
                    let n = self.fx_hit_test(i, hit.max_targets, false);
                    let targets = self.fx_buf[..n].to_vec();
                    for u in targets {
                        self.fx_apply_hit(i, u, &hit);
                    }
                    if n > 0 {
                        let sounds = self.setup.magic[key].sounds.clone();
                        self.play(&sounds, self.fx.x[i] as f64);
                    }
                }
            }
            Def::Spell(key) => {
                for _ in 0..reached(&self.setup.spells[key].frames) {
                    self.fx_spell_event(i, key);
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

    pub(super) fn fx_spell_event(&mut self, i: usize, key: usize) {
        let s = &self.setup.spells[key];
        let (kind, power, hit) = (s.kind, s.power, s.hit);
        if kind == SpellKind::Firstaid {
            for h in 0..self.heroes.len() {
                if let Some(i) = self.hero_unit(h) {
                    let amount = self.u.max_hp[i] as f64 * 0.6;
                    self.heal(i, amount);
                }
            }
            return;
        }
        let ally = kind.on_allies();
        // comme dans le jeu Flash : un sort contre l'ennemi frappe au plus 11 unités, un sort allié
        // (soin, rage, régénération, bouclier) toutes celles de sa zone
        let n = self.fx_hit_test(i, if ally { usize::MAX } else { 11 }, ally);
        if n > 0 && !ally {
            let sounds = self.setup.spells[key].sounds.clone();
            self.play(&sounds, self.fx.x[i] as f64);
        }
        let targets = self.fx_buf[..n].to_vec();
        for u in targets {
            match (kind, kind.buff()) {
                (SpellKind::Heal, _) => self.heal(u, power),
                (_, Some(b)) => self.set_buff(u, b),
                _ => self.fx_apply_hit(i, u, &hit),
            }
        }
    }

    /// Unités touchées par la zone de frappe de l'effet i (dans `fx_buf`).
    pub(super) fn fx_hit_test(&mut self, i: usize, max: usize, allies: bool) -> usize {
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

    pub(super) fn fx_apply_hit(&mut self, i: usize, u: usize, h: &HitParams) {
        let f = &self.fx;
        let dir = sign_or(f.vx[i] as f64, if f.flip[i] != 0 { -(f.flip[i] as f64) } else { 1.0 });
        let (atk, elemental) = (f.atk[i] as f64, f.elemental[i]);
        if f.fixed[i] != 0 {
            self.hit_fixed(u, atk * h.mult, h.effect, elemental, h.chance, h.knock, h.fatality);
        } else {
            let (team, attack_type, atk_b) = (f.team[i], f.attack_type[i], f.atk_b[i] as f64);
            self.hit_by(team, atk, attack_type, elemental, dir, u, h, atk_b);
        }
    }
}

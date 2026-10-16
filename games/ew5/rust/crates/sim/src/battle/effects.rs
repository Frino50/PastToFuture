//! Les effets : projectiles, magies, sorts, impacts, sang et débris, à chaque pas.

use super::*;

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
    pub mode: Vec<Mode>,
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
pub(super) struct Source {
    pub(super) team: u8,
    pub(super) owner: i32,
    pub(super) atk: f64,
    pub(super) atk_b: f64,
    pub(super) attack_type: String,
    pub(super) elemental: String,
    pub(super) fixed: bool,
}

impl Source {
    pub(super) fn fixed(team: u8, atk: f64, elemental: &str) -> Self {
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

impl Battle {
    pub(super) fn fx_grow(&mut self, n: usize) {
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

    pub(super) fn fx_kind(&self, i: usize) -> &FxKind {
        &self.setup.fx_kinds[self.fx.kind[i] as usize]
    }

    pub(super) fn fx_add(&mut self, symbol: &str, mode: Mode, x: f64, y: f64, src: &Source, def: Def) -> i32 {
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

    pub(super) fn unit_source(&self, u: usize) -> Source {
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
    pub(super) fn fx_shoot(&mut self, u: usize, ammo_name: &str, dy: f64, speed: f64, aimed: bool) {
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
        let mode = if ammo.bomb { Mode::Bomb } else { Mode::Projectile };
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
    pub(super) fn fx_magic(&mut self, u: usize) {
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
        let i = self.fx_add(&m.symbol, Mode::Anim, x, y, &src, Def::Magic(key));
        if i >= 0 {
            self.fx.flip[i as usize] = -self.u.dir[u];
        }
        for (n, v) in m.cast.iter().flatten() {
            self.sound(n, *v, x);
        }
    }

    pub(super) fn fx_visual(&mut self, name: &str, x: f64, y: f64, dir: f64, scale: f64) {
        let Some(symbol) = self.setup.hit_fx.get(name).cloned() else {
            return;
        };
        let i = self.fx_add(&symbol, Mode::Visual, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            self.fx.flip[i as usize] = (-dir) as i8;
            self.fx.scale[i as usize] = scale as f32;
        }
    }

    pub(super) fn blood_symbol(&self, color: &str, n: usize) -> Option<String> {
        self.setup.blood.get(color).map(|b| b[n].clone())
    }

    pub(super) fn fx_blood(&mut self, color: &str, kind: usize, x: f64, y: f64, dir: f64) {
        let Some(sym) = self.blood_symbol(color, kind - 1) else { return };
        if !self.fx_index.contains_key(&sym) {
            return;
        }
        let i = self.fx_add(&sym, Mode::Visual, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            let i = i as usize;
            self.fx.flip[i] = (-dir) as i8;
            self.fx.scale[i] = (0.8 + self.random.next_f64() * 0.4) as f32;
            self.fx.gore[i] = 1;
        }
    }

    pub(super) fn fx_body_break(&mut self, parts: &[String], x: f64, floor_y: f64, mid_y: f64, flying: bool) {
        let src = Source::fixed(0, 0.0, "");
        if !flying && self.fx_index.contains_key("blood_explode_mc") {
            let i = self.fx_add("blood_explode_mc", Mode::Visual, x, mid_y, &src, Def::None);
            self.fx.gore[i as usize] = 1;
        }
        for sym in parts {
            if !self.fx_index.contains_key(sym) {
                continue;
            }
            let i = self.fx_add(sym, Mode::Part, x, floor_y, &src, Def::None) as usize;
            self.fx.gore[i] = 1;
            self.fx.vx[i] = (-2.0 + self.random.next_f64() * 4.0) as f32;
            self.fx.vy[i] = (-(6.0 + self.random.next_f64() * 3.0)) as f32;
            self.fx.life[i] = (((20.0 + self.random.next_f64() * 10.0) * std::f64::consts::PI) / 180.0) as f32;
        }
    }

    pub(super) fn fx_blood_splat(&mut self, color: &str, x: f64, y: f64) {
        let Some(sym) = self.blood_symbol(color, 2) else { return };
        if !self.fx_index.contains_key(&sym) || self.decals >= MAX_DECALS {
            return;
        }
        self.decals += 1;
        let i = self.fx_add(&sym, Mode::Decal, x, y, &Source::fixed(0, 0.0, ""), Def::None);
        if i >= 0 {
            let i = i as usize;
            self.fx.life[i] = (100.0 + self.random.next_f64() * 100.0) as f32;
            self.fx.gore[i] = 1;
        }
    }

    /// summonSpell.
    pub(super) fn fx_cast(&mut self, name: &str, x: f64, team: u8) -> bool {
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
            return self.fx_add(&s.symbol, Mode::Anim, hx, 0.0, &src, def()) >= 0;
        }
        for (n, v) in s.cast.iter().flatten() {
            self.sound(n, *v, x);
        }
        if s.kind == "build" {
            return self.build(s.building.as_deref().unwrap_or(""), x);
        }
        if s.kind == "arrows" {
            for _ in 0..=50 {
                let tx = x - 50.0 + self.random.next_f64() * 100.0;
                let y = -320.0 - 50.0 - self.random.next_f64() * 100.0;
                let i = self.fx_add(&s.symbol, Mode::Rain, tx - 100.0 - 320.0, y, &src, def());
                if i < 0 {
                    return false;
                }
                let i = i as usize;
                self.fx.vx[i] = (10.0 + self.random.next_f64() * 10.0) as f32;
                self.fx.vy[i] = (10.0 + self.random.next_f64() * 10.0) as f32;
                self.fx.life[i] = ((20.0 + self.random.next_f64() * 20.0) * 24.0) as f32;
            }
            return true;
        }
        for p in &s.parts {
            if s.kind == "meteor" {
                let px = x + p.dx;
                let sx = px - 300.0 + self.random.next_f64() * 600.0;
                let sy = -320.0 - 200.0;
                let i = self.fx_add(&s.symbol, Mode::Meteor, sx, sy, &src, def());
                if i < 0 {
                    return false;
                }
                let i = i as usize;
                let a = atan2(0.0 - sy, px - sx);
                let sp = 10.0 + self.random.next_f64() * 20.0;
                self.fx.vx[i] = (cos(a) * sp) as f32;
                self.fx.vy[i] = (sin(a) * sp) as f32;
                self.fx.frame[i] = (-p.delay) as f32;
                continue;
            }
            let mode = if s.kind == "tornado" { Mode::Tornado } else { Mode::Anim };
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
    pub(super) fn fx_step(&mut self) {
        let mut i: isize = 0;
        while (i as usize) < self.fx_count {
            if self.fx_step_one(i as usize) {
                i -= 1; // l'effet a été retiré : le dernier a pris sa place
            }
            i += 1;
        }
    }

    /// Un effet ; renvoie true s'il a été retiré (remove(i--) en TypeScript).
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
        if mode == Mode::Bomb {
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

    pub(super) fn fx_spell_event(&mut self, i: usize, key: &str) {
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
        let (atk, elemental) = (f.atk[i] as f64, f.elemental[i].clone());
        if f.fixed[i] != 0 {
            self.hit_fixed(u, atk * h.mult, &h.effect, &elemental, h.impact, h.push, h.fatality);
        } else {
            let (team, attack_type, atk_b) = (f.team[i], f.attack_type[i].clone(), f.atk_b[i] as f64);
            self.hit_by(team, atk, &attack_type, &elemental, dir, u, h, atk_b);
        }
    }
}

//! Les unités : création, rangement, animation, et recherche des cibles (unités triées par
//! position, ennemis dans une zone, cible à portée).

use super::*;

/// Tableaux des unités, un par propriété (de taille `capacity`) ; en lecture pour le rendu
/// (`Battle::units`).
#[derive(Default)]
pub struct Units {
    pub alive: Vec<u8>,
    pub team: Vec<u8>,
    pub kind: Vec<u8>,
    pub state: Vec<State>,
    pub anim: Vec<Anim>,
    pub group: Vec<u8>,
    pub role: Vec<Role>,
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
    /// prochaine sortie d'unité d'un bâtiment (château)
    pub t_spawn: Vec<f32>,
    pub t_burn: Vec<f32>,
    pub t_poison: Vec<f32>,
    pub t_freeze: Vec<f32>,
    pub t_shock: Vec<f32>,
    pub burn_dmg: Vec<f32>,
    pub poison_dmg: Vec<f32>,
    pub fresh: Vec<u8>,
}

impl Battle {
    pub(super) fn grow(&mut self, min: usize) {
        let mut cap = self.capacity.max(1024);
        while cap < min {
            cap *= 2;
        }
        let u = &mut self.u;
        grow_all!(u, cap; alive, team, kind, state, anim, group, role, dir, next_event, x, prev_x, y, lift, prev_lift, lift_v, vx, hp,
            max_hp, atk, scale, speed, post, move_to, action_timer, anim_time, t_rage, t_shield, t_regen, t_recover, t_regen2, t_spawn, t_burn,
            t_poison, t_freeze, t_shock, burn_dmg, poison_dmg, fresh);
        for t in 0..2 {
            self.sorted_idx[t].resize(cap, 0);
            self.sorted_x[t] = vec![0.0; cap];
        }
        self.capacity = cap;
    }

    pub(super) fn spawn(&mut self, kind_id: usize, team: u8, x: f64, y: f64, opts: &SpawnOpts) -> usize {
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
        u.role[i] = opts.role.unwrap_or(if structure { Role::Structure } else { Role::Unit });
        u.dir[i] = if team == 0 { 1 } else { -1 };
        u.x[i] = x as f32;
        u.prev_x[i] = x as f32;
        u.y[i] = y as f32;
        u.lift[i] = 0.0;
        u.prev_lift[i] = 0.0;
        u.lift_v[i] = 0.0;
        u.vx[i] = 0.0;
        let hp = nonzero_or(opts.hp, k_hp) as f32;
        u.hp[i] = hp;
        u.max_hp[i] = hp;
        u.atk[i] = nonzero_or(opts.attack, k_attack) as f32;
        u.scale[i] = nonzero_or(opts.scale, 1.0) as f32;
        u.speed[i] = ((k_speed + self.random.next_f64() * 0.5 * FLASH_FPS) * nonzero_or(Some(self.setup.rules.pace), 1.0)) as f32;
        let post = opts.post.unwrap_or(x) as f32;
        u.post[i] = post;
        u.move_to[i] = post;
        u.action_timer[i] = (self.random.next_f64() * AI_DELAY) as f32;
        for t in [
            &mut u.t_recover,
            &mut u.t_regen2,
            &mut u.t_spawn,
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
        self.set_anim(i, State::Idle, Anim::Standby);
        self.u.anim_time[i] = self.random.next_f64() as f32;
        self.alive_count += 1;
        self.spawn_version = self.spawn_version.wrapping_add(1);
        self.u.fresh[i] = 1;
        self.pending.push(i);
        i
    }

    pub(super) fn clear(&mut self) {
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
    pub(super) fn command_group(&mut self, team: u8, group: u8, x: f64) {
        for i in 0..self.high {
            if self.u.alive[i] != 0 && self.u.team[i] == team && self.u.group[i] == group && self.u.state[i] != State::Dead {
                let p = if self.u.role[i] == Role::Hero {
                    x
                } else {
                    x - 50.0 + self.random.next_f64() * 100.0
                } as f32;
                self.u.post[i] = p;
                self.u.move_to[i] = p;
            }
        }
    }

    pub(super) fn remove(&mut self, i: usize) {
        self.u.alive[i] = 0;
        self.free.push(i);
        self.alive_count -= 1;
    }

    pub(super) fn set_anim(&mut self, i: usize, state: State, anim: Anim) {
        self.u.state[i] = state;
        self.u.anim[i] = anim;
        self.u.anim_time[i] = 0.0;
    }

    pub(super) fn anim_duration(&self, i: usize) -> f64 {
        self.kind_of(i).anims[self.u.anim[i] as usize].length / self.setup.fps
    }

    pub(super) fn is_alive_unit(&self, i: usize) -> bool {
        self.u.alive[i] == 1 && self.u.state[i] != State::Dead
    }

    /// Un héros en vie (le premier qui l'est).
    pub(super) fn hero_alive(&self) -> Option<usize> {
        (0..self.heroes.len()).find_map(|h| self.hero_unit(h))
    }

    pub(super) fn attack_of(&self, i: usize) -> f64 {
        if self.u.t_rage[i] > 0.0 {
            self.u.atk[i] as f64 * 1.5
        } else {
            self.u.atk[i] as f64
        }
    }

    pub(super) fn body_height(&self, i: usize) -> f64 {
        let b = self.kind_of(i).body;
        (b[3] - b[1]) * self.u.scale[i] as f64
    }

    pub(super) fn build_targets(&mut self) {
        if self.pending.len() > 256 {
            self.full_sort();
        } else {
            for t in 0..2 {
                let mut n = 0;
                for j in 0..self.sorted_count[t] {
                    let i = self.sorted_idx[t][j] as usize;
                    if self.u.alive[i] != 0 && self.u.fresh[i] == 0 && self.u.state[i] != State::Dead && self.u.team[i] as usize == t {
                        self.sorted_idx[t][n] = i as i32;
                        n += 1;
                    }
                }
                for j in 0..self.pending.len() {
                    let i = self.pending[j];
                    if self.u.alive[i] != 0 && self.u.team[i] as usize == t && self.u.state[i] != State::Dead {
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

    pub(super) fn full_sort(&mut self) {
        let mut keys: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for i in 0..self.high {
            if self.u.alive[i] == 0 || self.u.state[i] == State::Dead {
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

    pub(super) fn lower_bound(&self, t: usize, v: f64) -> usize {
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

    pub(super) fn body_x(&self, e: usize) -> (f64, f64) {
        let b = self.kind_of(e).body;
        let (ex, ed, es) = (self.u.x[e] as f64, self.u.dir[e], self.u.scale[e] as f64);
        if ed < 0 {
            (ex + b[0] * es, ex + b[2] * es)
        } else {
            (ex - b[2] * es, ex - b[0] * es)
        }
    }

    /// Ennemis dont le corps touche la zone `area` de l'unité i regardant vers `dir`.
    pub(super) fn enemies_in_box(&mut self, i: usize, area: Box4, dir: f64, max: usize) -> usize {
        self.in_box(i, false, area, dir, max)
    }

    /// Alliés de `i` (ni lui ni les bâtiments) dont le corps touche la zone, dans `hit_buf`.
    pub(super) fn allies_in_box(&mut self, i: usize, area: Box4, dir: f64) -> usize {
        self.in_box(i, true, area, dir, usize::MAX)
    }

    fn in_box(&mut self, i: usize, allies: bool, area: Box4, dir: f64, max: usize) -> usize {
        let (x, s) = (self.u.x[i] as f64, self.u.scale[i] as f64);
        let h0 = if dir < 0.0 { x + area[0] * s } else { x - area[2] * s };
        let h1 = if dir < 0.0 { x + area[2] * s } else { x - area[0] * s };
        let own = self.u.team[i] as usize;
        let t = if allies { own } else { 1 - own };
        let n = self.sorted_count[t];
        self.hit_buf.clear();
        let mut found = 0;
        let mut j = self.lower_bound(t, h0 - self.max_body * 1.5);
        while j < n && self.sorted_x[t][j] as f64 <= h1 + self.max_body * 1.5 {
            let e = self.sorted_idx[t][j] as usize;
            let (bx0, bx1) = self.body_x(e);
            let other = !allies || e != i && self.u.role[e] != Role::Structure;
            if other && bx1 >= h0 && bx0 <= h1 {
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
    pub(super) fn units_in_rect(&self, team: usize, x0: f64, y0: f64, x1: f64, y1: f64, max: usize, out: &mut Vec<usize>) -> usize {
        let n = self.sorted_count[team];
        out.clear();
        let mut found = 0;
        let mut j = self.lower_bound(team, x0 - self.max_body * 1.5);
        while j < n && self.sorted_x[team][j] as f64 <= x1 + self.max_body * 1.5 {
            let e = self.sorted_idx[team][j] as usize;
            j += 1;
            if self.u.state[e] == State::Dead {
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

    /// Un ennemi touche l'avant du corps de i (de son centre au bout de son corps, vers `dir`).
    pub(super) fn enemy_at_front(&mut self, i: usize, dir: f64) -> bool {
        let b = self.kind_of(i).body;
        self.enemies_in_box(i, [b[0], b[1], 0.0, b[3]], dir, 1) > 0
    }

    /// Le premier ennemi à portée d'attaque.
    pub(super) fn target_in_reach(&mut self, i: usize) -> Option<usize> {
        let reach = self.kind_of(i).reach;
        let dir = self.u.dir[i] as f64;
        (self.enemies_in_box(i, reach, dir, 1) > 0).then(|| self.hit_buf[0])
    }

    /// Position de l'ennemi le plus proche du poste, s'il y en a un à vue.
    pub(super) fn enemy_near_post(&self, i: usize) -> Option<f64> {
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
            return Some(best);
        }
        None
    }
}

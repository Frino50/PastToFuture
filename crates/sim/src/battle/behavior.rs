//! Le comportement des unités à chaque pas : déplacement vers leur poste ou leur cible, attaque,
//! chute, mort.

use super::*;

impl Battle {
    /// Un pas pour toutes les unités.
    pub(super) fn world_step(&mut self) {
        self.build_targets();
        self.group_count.iter_mut().for_each(|v| *v = 0);
        let mut i = 0;
        while i < self.high {
            self.unit_step(i);
            i += 1;
        }
        self.fx_step();
    }

    pub(super) fn unit_step(&mut self, i: usize) {
        if self.u.alive[i] == 0 {
            return;
        }
        self.u.prev_x[i] = self.u.x[i];
        self.u.prev_lift[i] = self.u.lift[i];
        let kind = self.u.kind[i] as usize;
        let before = self.u.anim_time[i] as f64;
        self.u.anim_time[i] = (before + DT) as f32;
        self.u.action_timer[i] = (self.u.action_timer[i] as f64 - DT) as f32;
        self.dash(i, kind, before);

        if self.u.state[i] == State::Dead {
            self.run_death(i, kind, before);
            if self.u.role[i] != Role::Structure
                && self.u.role[i] != Role::Hero
                && self.u.anim_time[i] as f64 > self.anim_duration(i) + FADE_TIME
            {
                self.remove(i);
            }
            return;
        }
        self.group_count[self.u.group[i] as usize] += 1;
        self.update_timers(i);
        if self.u.state[i] == State::Dead {
            return;
        }
        let st = self.u.state[i];
        let (k_reach, k_cooldown, k_attacks, k_ranged, k_speed) = {
            let k = &self.setup.kinds[kind];
            (k.reach, k.cooldown, k.attacks, k.ranged, k.speed)
        };

        self.structure_spawn(i, kind);
        if self.u.role[i] == Role::Structure {
            if st == State::Attack {
                self.run_attack(i, kind, before);
                if self.u.state[i] == State::Attack && self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                    self.set_anim(i, State::Idle, Anim::Standby);
                }
            } else if self.u.action_timer[i] <= 0.0 && k_cooldown > 0.0 {
                self.u.action_timer[i] = AI_DELAY as f32;
                let dir = if self.u.dir[i] != 0 { self.u.dir[i] as f64 } else { -1.0 };
                // une grotte fait sortir ses unités tout au long de la bataille ; les autres
                // portails, seulement quand un ennemi est à portée
                let always = self.portals.get(&i).is_some_and(|p| p.cave);
                if always || self.enemies_in_box(i, k_reach, dir, 1) > 0 {
                    self.u.action_timer[i] = self.attack_delay(k_cooldown) as f32;
                    self.u.next_event[i] = 0;
                    self.set_anim(i, State::Attack, Anim::Attack);
                    self.portal_action(i);
                }
            }
            return;
        }

        // Comme l'original (clip.y < _y_floor) : toute unité au-dessus du sol tombe,
        // même si un coup « stun » reçu en l'air l'a fait passer en State::Hit.
        if st == State::Fly || self.u.lift[i] < 0.0 {
            if st != State::Fly {
                self.set_anim(i, State::Fly, Anim::Fly);
            }
            let u = &mut self.u;
            u.lift_v[i] = (u.lift_v[i] as f64 + 0.9 * FF) as f32;
            u.lift[i] = (u.lift[i] as f64 + u.lift_v[i] as f64 * FF) as f32;
            u.x[i] = (u.x[i] as f64 + u.vx[i] as f64 * FF) as f32;
            if u.lift[i] >= 0.0 {
                u.lift[i] = 0.0;
                u.lift_v[i] = 0.0;
                u.vx[i] = 0.0;
                self.set_anim(i, State::Hit, Anim::Recover);
                // son d'atterrissage selon la taille de l'unité
                let x = self.u.x[i] as f64;
                match self.setup.kinds[kind].size {
                    Size::Small => self.sound("hit_landing", 1.0, x),
                    Size::Medium => self.sound("hit_landing2", 0.6, x),
                    Size::Big => self.sound("hit_landing2", 1.0, x),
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
            if self.u.anim[i] != Anim::HitStun {
                self.set_anim(i, State::Hit, Anim::HitStun);
            }
            return;
        }
        if st == State::Hit {
            if self.u.anim[i] == Anim::HitStun || self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                self.set_anim(i, State::Idle, Anim::Standby);
            }
            return;
        }
        if st == State::Attack {
            self.run_attack(i, kind, before);
            if self.u.state[i] == State::Attack && self.u.anim_time[i] as f64 >= self.anim_duration(i) {
                self.set_anim(i, State::Idle, Anim::Standby);
            }
            return;
        }

        // Move / Idle
        if st == State::Idle && self.u.anim[i] == Anim::Standby {
            self.run_idle(i, kind, before);
            if self.u.state[i] != State::Idle {
                return;
            }
        }
        let enemy_side: f64 = if self.u.team[i] == 0 { 1.0 } else { -1.0 };
        let retreating = (self.u.move_to[i] as f64 - self.u.x[i] as f64) * enemy_side < -4.0;
        let ready = self.u.action_timer[i] <= 0.0;
        if !retreating && ready {
            if k_attacks && self.enemies_in_box(i, k_reach, enemy_side, 1) > 0 {
                self.u.dir[i] = enemy_side as i8;
                self.u.action_timer[i] = self.attack_delay(k_cooldown) as f32;
                self.u.next_event[i] = 0;
                self.set_anim(i, State::Attack, Anim::Attack);
                return;
            }
            self.u.move_to[i] = self.enemy_near_post(i).map_or(self.u.post[i], |x| x as f32);
            self.u.action_timer[i] = AI_DELAY as f32;
        }
        let delta = self.u.move_to[i] as f64 - self.u.x[i] as f64;
        let may_move = if k_attacks && !retreating {
            // pendant la recharge de son attaque, ne dépasse pas un ennemi : à distance, s'arrête
            // dès qu'il est à portée ; au corps à corps, avance jusqu'à le toucher (l'avant de son
            // corps)
            if k_ranged {
                self.enemies_in_box(i, k_reach, enemy_side, 1) == 0
            } else {
                !self.enemy_at_front(i, enemy_side)
            }
        } else {
            !k_ranged || st == State::Move || retreating || ready || self.enemies_in_box(i, k_reach, enemy_side, 1) == 0
        };
        let walk = !self.setup.kinds[kind].walk.is_empty();
        if delta.abs() > 4.0 && (k_speed > 0.0 || walk) && may_move {
            let d = if delta > 0.0 { 1.0 } else { -1.0 };
            self.u.dir[i] = d as i8;
            let step_x = if walk {
                self.walk_step(i, kind, before)
            } else {
                self.u.speed[i] as f64 * DT
            };
            self.u.x[i] = if delta.abs() <= step_x {
                self.u.move_to[i]
            } else {
                (self.u.x[i] as f64 + d * step_x) as f32
            };
            if st != State::Move {
                self.set_anim(i, State::Move, Anim::Move);
            }
        } else {
            self.u.dir[i] = enemy_side as i8;
            if st != State::Idle {
                self.set_anim(i, State::Idle, Anim::Standby);
            }
        }
    }

    /// Événements de l'attaque en cours franchis pendant ce pas.
    pub(super) fn run_attack(&mut self, i: usize, kind: usize, before: f64) {
        loop {
            let ne = self.u.next_event[i] as usize;
            let Some(ev) = self.setup.kinds[kind].events.get(ne).cloned() else {
                return;
            };
            if !crossed(before, self.u.anim_time[i] as f64, ev.time()) {
                return;
            }
            self.u.next_event[i] = self.u.next_event[i].wrapping_add(1);
            self.fire(i, kind, ev);
            if self.u.state[i] != State::Attack {
                return;
            }
        }
    }

    /// Événements du repos (animation qui boucle) franchis pendant ce pas.
    fn run_idle(&mut self, i: usize, kind: usize, before: f64) {
        let d = self.anim_duration(i);
        if d <= 0.0 {
            return;
        }
        let (a, b) = (before % d, self.u.anim_time[i] as f64 % d);
        for n in 0..self.setup.kinds[kind].idle_events.len() {
            let ev = self.setup.kinds[kind].idle_events[n].clone();
            let t = ev.time();
            let hit = if a <= b { crossed(a, b, t) } else { t > a || t <= b };
            if hit {
                self.fire(i, kind, ev);
                if self.u.state[i] != State::Idle {
                    return;
                }
            }
        }
    }

    /// Événements de l'animation de mort franchis pendant ce pas (l'explosion du bomber).
    fn run_death(&mut self, i: usize, kind: usize, before: f64) {
        for n in 0..self.setup.kinds[kind].death_events.len() {
            let ev = self.setup.kinds[kind].death_events[n].clone();
            if crossed(before, self.u.anim_time[i] as f64, ev.time()) {
                self.fire(i, kind, ev);
            }
        }
    }

    /// Élans de l'animation en cours (setDashMove) : l'unité avance droit devant, jusqu'à toucher
    /// un ennemi (l'élan d'un coup ne traverse ni unité ni bâtiment). Seul le bomber mourant fonce
    /// dans le tas pour y exploser.
    fn dash(&mut self, i: usize, kind: usize, before: f64) {
        let step = travel(&self.setup.kinds[kind].dashes, self.u.anim[i] as usize, before);
        let dir = self.u.dir[i] as f64;
        if step != 0.0 && (self.u.state[i] == State::Dead || !self.enemy_at_front(i, dir)) {
            self.u.x[i] = (self.u.x[i] as f64 + self.u.dir[i] as f64 * step) as f32;
        }
    }

    /// Pas d'une unité qui marche par à-coups (setSpeed) : selon le moment de sa marche, qui boucle.
    fn walk_step(&self, i: usize, kind: usize, before: f64) -> f64 {
        if self.u.anim[i] != Anim::Move {
            return 0.0;
        }
        let d = self.anim_duration(i);
        let t = if d > 0.0 { before % d } else { before };
        let walk = &self.setup.kinds[kind].walk;
        // un pas qui finit le tour de marche en commence un autre
        let step = travel(walk, Anim::Move as usize, t)
            + if d > 0.0 && t + DT > d {
                travel(walk, Anim::Move as usize, t - d)
            } else {
                0.0
            };
        step * nonzero_or(Some(self.setup.rules.pace), 1.0)
    }

    fn fire(&mut self, i: usize, kind: usize, ev: AttackEvent) {
        match ev {
            AttackEvent::Hit { hit, area, fx, sounds, .. } => {
                let dir = self.u.dir[i] as f64;
                let n = self.enemies_in_box(i, area, dir, hit.max_targets);
                let targets: Vec<usize> = self.hit_buf[..n].to_vec();
                let (attack_type, elemental, atk_b) = {
                    let k = &self.setup.kinds[kind];
                    (k.attack_type, k.elemental, k.attack_building)
                };
                for e in targets {
                    let atk = self.attack_of(i);
                    let dir = self.u.dir[i] as f64;
                    self.hit_by(self.u.team[i], atk, attack_type, elemental, dir, e, &hit, atk_b);
                }
                if n > 0 {
                    if let Some(f) = fx {
                        let (x, y, dir, s) = (self.u.x[i] as f64, self.u.y[i] as f64, self.u.dir[i] as f64, self.u.scale[i] as f64);
                        self.fx_visual(f.kind, x - dir * f.dx * s, y + f.dy * s, dir, f.scale);
                    }
                    self.play(&sounds, self.u.x[i] as f64);
                }
            }
            AttackEvent::Sound { name, volume, .. } => self.sound(&name, volume, self.u.x[i] as f64),
            AttackEvent::Shot {
                ammo,
                dx,
                dy,
                speed,
                speed_rand,
                aimed,
                lift,
                ..
            } => {
                let sp = speed + self.random.next_f64() * speed_rand;
                self.fx_shoot(i, ammo, dx, dy, sp, aimed, lift);
            }
            AttackEvent::Magic { .. } => self.fx_magic(i),
            AttackEvent::Die { .. } => self.die(i),
            AttackEvent::Heal { amount, area, .. } => {
                let n = self.allies_in_box(i, area, self.u.dir[i] as f64);
                let allies: Vec<usize> = self.hit_buf[..n].to_vec();
                for u in allies {
                    let a = (amount * 0.9 + amount * self.random.next_f64() * 0.2).trunc();
                    self.heal(u, a);
                }
            }
        }
    }
}

/// Distance parcourue pendant un pas commencé à `t` (s depuis le début de l'animation `anim`) :
/// la part du pas passée dans chaque élan, à sa vitesse.
fn travel(spans: &[Dash], anim: usize, t: f64) -> f64 {
    spans
        .iter()
        .filter(|s| s.anim == anim)
        .map(|s| s.speed * FLASH_FPS * ((t + DT).min(s.to) - t.max(s.from)).max(0.0))
        .sum()
}

/// Instant `t` franchi pendant un pas de `before` à `now` ; un instant 0 l'est au premier pas.
fn crossed(before: f64, now: f64, t: f64) -> bool {
    (before < t || before == 0.0 && t == 0.0) && now >= t
}

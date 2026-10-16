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

        if self.u.state[i] == State::Dead {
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
            let target = self.enemy_near_post(i);
            self.u.move_to[i] = if target.is_nan() { self.u.post[i] } else { target as f32 };
            self.u.action_timer[i] = AI_DELAY as f32;
        }
        let delta = self.u.move_to[i] as f64 - self.u.x[i] as f64;
        let may_move = if k_attacks && !retreating {
            // pendant la recharge de son attaque, ne dépasse pas un ennemi : à distance, s'arrête
            // dès qu'il est à portée ; au corps à corps, avance jusqu'à le toucher (l'avant de son
            // corps)
            let b = self.setup.kinds[kind].body;
            let area = if k_ranged { k_reach } else { [b[0], b[1], 0.0, b[3]] };
            self.enemies_in_box(i, area, enemy_side, 1) == 0
        } else {
            !k_ranged || st == State::Move || retreating || ready || self.enemies_in_box(i, k_reach, enemy_side, 1) == 0
        };
        if delta.abs() > 4.0 && k_speed > 0.0 && may_move {
            let d = if delta > 0.0 { 1.0 } else { -1.0 };
            self.u.dir[i] = d as i8;
            let step_x = self.u.speed[i] as f64 * DT;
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
                    let sp = speed + self.random.next_f64() * speed_rand;
                    self.fx_shoot(i, &ammo, dy, sp, aimed);
                }
                AttackEvent::Magic { .. } => self.fx_magic(i),
            }
            if self.u.state[i] != State::Attack {
                return;
            }
        }
    }
}

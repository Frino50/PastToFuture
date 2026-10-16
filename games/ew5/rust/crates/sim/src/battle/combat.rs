//! Le combat : coups reçus (dégâts, résistances, réactions, fatalités, sang), soins, bonus
//! et états (brûlure, poison, gel, foudre…), et leurs minuteries.

use super::*;

impl Battle {
    /// setHitTest : coup d'une unité (ou de son projectile / sa magie).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hit_by(
        &mut self,
        team: u8,
        atk: f64,
        attack_type: AttackType,
        elemental: Element,
        dir: f64,
        e: usize,
        h: &HitParams,
        atk_building: f64,
    ) {
        if !self.is_alive_unit(e) || self.u.team[e] == team {
            return;
        }
        let ke = self.kind_of(e);
        let (resist, reduce) = (ke.resist.get(attack_type), ke.reduce_damage);
        let mut dmg = atk * h.mult + self.random.next_f64() * 10.0;
        if self.u.role[e] == Role::Structure {
            dmg += atk_building * h.mult;
        }
        dmg -= dmg * resist_mult(resist);
        dmg -= dmg * reduce;
        if self.u.t_shield[e] > 0.0 {
            dmg *= 0.5;
        }
        if self.random.next_f64() <= 0.05 {
            dmg *= 2.0;
        }
        dmg = dmg.floor();
        if dmg < 0.0 {
            return;
        }
        self.apply_damage(e, dmg, team as usize);
        self.say(e, format!("-{}", whole(dmg)), 0.0);
        self.bleed(e);
        if self.u.state[e] == State::Dead {
            self.fatality(e, h.fatality);
            return;
        }
        self.reactions(e, dmg, h.effect, h.impact, dir * h.push.abs(), elemental);
        self.command_ai(e);
    }

    /// commandAI : un ennemi touché prend pour poste la position du héros (± 50 px), sinon une
    /// unité immobile (unités placées par le niveau, boss) resterait à son poste de départ.
    pub(super) fn command_ai(&mut self, e: usize) {
        if self.u.team[e] != 1 || self.u.role[e] == Role::Structure {
            return;
        }
        let Some(hero) = self.hero_alive() else { return };
        let hero_x = (self.u.x[hero] as f64).trunc();
        if hero_x == 0.0 {
            return;
        }
        let mut p = hero_x - 50.0 + self.random.next_f64() * 100.0;
        if p < 50.0 {
            p = 100.0 - self.random.next_f64() * 50.0;
        }
        self.u.post[e] = p as f32;
        self.u.move_to[e] = p as f32;
    }

    /// setDamageHit : dégâts fixes (sorts).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hit_fixed(
        &mut self,
        e: usize,
        damage: f64,
        effect: HitEffect,
        elemental: Element,
        impact: f64,
        push: f64,
        fatality: f64,
    ) {
        if !self.is_alive_unit(e) {
            return;
        }
        let mut dmg = damage + self.random.next_f64() * 10.0;
        if self.random.next_f64() <= 0.05 {
            dmg *= 2.0;
        }
        dmg = dmg.floor();
        let by = 1 - self.u.team[e] as usize;
        self.apply_damage(e, dmg, by);
        self.say(e, format!("-{}", whole(dmg)), 0.0);
        self.bleed(e);
        if self.u.state[e] == State::Dead {
            self.fatality(e, fatality);
            return;
        }
        let push = 1.0 + self.random.next_f64() * push;
        self.reactions(e, dmg, effect, impact, push, elemental);
        self.command_ai(e);
    }

    pub(super) fn fatality(&mut self, e: usize, fatality: f64) {
        let k = self.kind_of(e);
        if !k.can_hit || self.u.role[e] == Role::Structure {
            return;
        }
        let chance = (fatality - k.guard.fatality).max(0.0);
        if chance <= 0.0 || self.random.next_f64() > chance {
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

    pub(super) fn apply_damage(&mut self, e: usize, dmg: f64, by_team: usize) {
        self.u.hp[e] = (self.u.hp[e] as f64 - dmg) as f32;
        if self.u.hp[e] <= 0.0 {
            self.kills[by_team] += 1;
            if self.u.role[e] == Role::Hero || self.u.role[e] == Role::Boss {
                let name = if self.u.team[e] == 0 { "hit_slayhero" } else { "hit_slayhero2" };
                self.sound(name, 0.8, self.u.x[e] as f64);
            }
            self.die(e);
        }
    }

    /// Mort d'une unité, tuée ou de son fait (setDead : le bomber, qui explose ensuite).
    pub(super) fn die(&mut self, e: usize) {
        self.u.hp[e] = 0.0;
        self.u.lift[e] = 0.0;
        self.u.lift_v[e] = 0.0;
        self.set_anim(e, State::Dead, Anim::Dead);
        self.on_death(e);
    }

    pub(super) fn bleed(&mut self, e: usize) {
        let k = self.kind_of(e);
        if k.blood.is_empty() {
            return;
        }
        let (blood, b) = (k.blood.clone(), k.body);
        let s = self.u.scale[e] as f64;
        let h = (b[3] - b[1]) * s;
        let off = 20.0 + self.random.next_f64() * 50f64.min(h - 20.0);
        let y = self.u.y[e] as f64 + self.u.lift[e] as f64;
        let big = if self.random.next_f64() < 0.3 { 1 } else { 2 };
        let (x, dir) = (self.u.x[e] as f64, self.u.dir[e] as f64);
        self.fx_blood(&blood, big, x, y - off, dir);
        if self.u.state[e] != State::Fly {
            let y = self.u.y[e] as f64;
            self.fx_blood_splat(&blood, x, y);
        }
    }

    pub(super) fn reactions(&mut self, e: usize, dmg: f64, effect: HitEffect, impact: f64, push: f64, elemental: Element) {
        let ke = self.kind_of(e);
        if self.u.role[e] == Role::Structure || !ke.can_hit {
            return;
        }
        let chance = (impact - ke.guard.against_effect(effect)).max(0.0);
        let guard_el = ke.guard.against_element(elemental);
        if self.random.next_f64() <= chance {
            self.hit_state(e, effect, push);
        } else if effect == HitEffect::Fly && self.random.next_f64() <= chance {
            self.hit_state(e, HitEffect::Stun, push);
        }
        if elemental != Element::None && self.random.next_f64() > guard_el {
            let u = &self.u;
            let said = match elemental {
                Element::Fire if u.t_burn[e] <= 0.0 => Some(("BURN", 1.0)),
                Element::Poison if u.t_poison[e] <= 0.0 => Some(("POISON", 3.0)),
                Element::Ice if u.t_freeze[e] <= 0.0 => Some(("FREEZE", 4.0)),
                Element::Thunder if u.t_shock[e] <= 0.0 => Some(("STUN", 5.0)),
                _ => None,
            };
            if let Some((text, style)) = said {
                self.say(e, text.to_string(), style);
            }
            let u = &mut self.u;
            match elemental {
                Element::Fire => {
                    u.burn_dmg[e] = (dmg * 0.2) as f32;
                    u.t_burn[e] = DOT_TIME as f32;
                    u.t_poison[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                Element::Poison => {
                    u.poison_dmg[e] = (dmg * 0.2) as f32;
                    u.t_poison[e] = DOT_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                Element::Ice => {
                    u.t_freeze[e] = STUN_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_poison[e] = 0.0;
                    u.t_shock[e] = 0.0;
                }
                Element::Thunder => {
                    u.t_shock[e] = STUN_TIME as f32;
                    u.t_burn[e] = 0.0;
                    u.t_poison[e] = 0.0;
                    u.t_freeze[e] = 0.0;
                }
                _ => {}
            }
        }
    }

    pub(super) fn hit_state(&mut self, e: usize, effect: HitEffect, push: f64) {
        if effect == HitEffect::Fly {
            self.u.vx[e] = (-1.0 + self.random.next_f64() * 2.0 + push) as f32;
            self.u.lift_v[e] = (-(8.0 + self.random.next_f64() * 2.0 + push.abs())) as f32;
            self.u.lift[e] = (self.u.lift[e] as f64 + self.u.lift_v[e] as f64 * 0.5) as f32;
            self.set_anim(e, State::Fly, Anim::Fly);
        } else if effect == HitEffect::Stun {
            self.u.vx[e] = push as f32;
            self.set_anim(e, State::Hit, Anim::Hit);
        }
    }

    pub(super) fn heal(&mut self, e: usize, amount: f64) {
        if !self.is_alive_unit(e) {
            return;
        }
        self.u.hp[e] = (self.u.max_hp[e] as f64).min(self.u.hp[e] as f64 + amount) as f32;
        self.say(e, format!("+{}", whole(amount.floor())), 2.0);
    }

    pub(super) fn set_buff(&mut self, e: usize, kind: &str) {
        if !self.is_alive_unit(e) || self.u.role[e] == Role::Structure {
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
    pub(super) fn tick_timer(t: &mut [f32], i: usize) -> bool {
        let before = t[i] as f64;
        t[i] = (before - FF).max(0.0) as f32;
        before > 0.0 && (before / DOT_PERIOD).floor() != (t[i] as f64 / DOT_PERIOD).floor()
    }

    pub(super) fn update_timers(&mut self, i: usize) {
        let by = 1 - self.u.team[i] as usize;
        if Self::tick_timer(&mut self.u.t_burn, i) && self.u.state[i] != State::Dead {
            let d = (self.u.burn_dmg[i] as f64 * (1.0 + self.random.next_f64() * 0.2)).floor();
            self.apply_damage(i, d, by);
            self.say(i, format!("-{}", whole(d)), 1.0);
        }
        if Self::tick_timer(&mut self.u.t_poison, i) && self.u.state[i] != State::Dead {
            let d = (self.u.poison_dmg[i] as f64 * (1.0 + self.random.next_f64() * 0.2)).floor();
            self.apply_damage(i, d, by);
            self.say(i, format!("-{}", whole(d)), 3.0);
        }
        if Self::tick_timer(&mut self.u.t_regen, i) {
            let amount = self.u.max_hp[i] as f64 * 0.05;
            self.heal(i, amount);
        }
        if self.u.state[i] == State::Idle && self.u.role[i] != Role::Structure {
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
                self.heal(i, regen);
            }
        }
        let u = &mut self.u;
        for t in [&mut u.t_rage, &mut u.t_shield, &mut u.t_freeze, &mut u.t_shock] {
            t[i] = (t[i] as f64 - FF).max(0.0) as f32;
        }
    }

    pub(super) fn attack_delay(&mut self, wait_action: f64) -> f64 {
        (wait_action * 24.0 + self.random.next_f64() * 24.0) / FLASH_FPS
    }
}

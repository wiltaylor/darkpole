use super::*;

#[derive(Clone, Copy)]
enum Hit {
    Tithe(usize, bool),
    Actor(usize, bool),
    Keg(usize),
    Wire(usize, usize),
    Binding(usize),
    Heart,
}
impl Game {
    pub fn damage(&mut self, amount: f32, from: Vec3, source: &str) {
        if self.motion.shield > 0. || self.run.hp <= 0. || self.signal == Signal::Victory {
            return;
        }
        let veteran = if self.run.veteran { 1.16 } else { 1. };
        let rally = if self.run.powered(Class::Soldier) { 0.6 } else { 1. };
        let incoming = amount * self.difficulty * veteran;
        let absorbed = if self.motion.mounted { self.hit_machine(incoming * 0.8) } else { 0. };
        let damage = (incoming - absorbed) * self.run.damage_taken(self.run.armour.worn) * rally;
        self.run.hp -= damage;
        self.timesince_hit = 0.;
        self.note = source.to_owned();
        self.hurt = (self.hurt + 0.18 + damage / 135.).min(0.87);
        self.last_damage = bearing((from - self.run.pos).flat());
        self.shake = (self.shake + 0.05 + damage * 0.0038).min(0.38);
        self.cue(Sound::Hurt);
    }
    pub fn hit_actor(&mut self, w: &World, id: usize, amount: f32, head: bool, p: Vec3) {
        self.resolve_hit(w, id, amount, head, p, None);
    }
    pub(super) fn ally_shot(&mut self, w: &World, id: usize, amount: f32, from: Vec3) {
        let end = self.actors[id].center();
        // The scout, relief squad and sentry draw the same level of
        // ammunition, without taking the player's gun-specific perks.
        let amount = amount * self.run.growth().damage;
        self.resolve_hit(w, id, amount, false, end, Some(from.flat()));
    }
    fn resolve_hit(&mut self, w: &World, id: usize, mut amount: f32, head: bool, p: Vec3, ally: Option<Vec2>) {
        if !self.alive(id) {
            return;
        }
        let kind = self.actors[id].kind;
        if self.warded(id) {
            // A visible, audible deflection instead of a silent invulnerable hit.
            if self.actors[id].flash <= 0. {
                self.cue(Sound::Bell);
                self.message(format!("Soul ward    /    close to {WARD_RANGE:.0} m"));
                self.burst(p, vec3(0.61, 0.37, 3.4), 21, 0.18, 7.);
            }
            self.actors[id].flash = 0.31;
            self.actors[id].tagged = self.actors[id].tagged.max(5.);
            return;
        }
        let stealth = ally.is_none() && !self.actors[id].aware() && !kind.wild() && !kind.boss();
        if stealth && self.run.has(Skill::Ghost) {
            amount *= 2.;
        }
        if ally.is_none() && kind.boss() && self.run.has(Skill::Executioner) {
            amount *= 1.4;
        }
        if head {
            amount *= if self.run.has(Skill::Deadeye) { 3. } else { 2.15 };
            if self.run.class() == Class::Marksman {
                amount *= 1.3;
            }
        }
        let a = &mut self.actors[id];
        a.hp = (a.hp - amount).max(0.);
        if !kind.passive() || a.quarry().is_some() {
            self.combat = 5.5;
        }
        a.wake(ally.unwrap_or_else(|| self.run.pos.flat()));
        if ally.is_some()
            && let Some(i) = a.group.site()
            && SITES[i].kind == SiteKind::Town
            && self.run.resistance[i] == Resistance::Unaware
        {
            self.run.resistance[i] = Resistance::Alerted;
        }
        a.tagged = a.tagged.max(2.8);
        a.flash = 0.109;
        if !kind.boss() && a.quarry().is_none() && (amount > 48. * a.toughness() || head) {
            a.stagger = 0.23;
            if a.burst_left > 0 {
                a.burst_left = 0;
                a.windup = 0.;
            }
        }
        let killed = a.hp <= 0.;
        if let Some(r) = a.quarry() {
            self.remember_beast(id, r);
            if killed {
                self.run.mark_hunt(w, r);
                self.save_due = true;
            }
        }

        if ally.is_none() {
            self.hit = if killed { 0.31 } else { 0.157 };
            self.headshot = head;
            self.fatal = killed;
        }
        let color = if kind.wild() { vec3(0.31, 0.005, 0.004) } else { vec3(1.16, 0.042, 0.008) };
        self.burst(p, color, if head { 13 } else { 6 }, 0.051, 4.);
        if !killed {
            if ally.is_none() {
                self.cue(if head { Sound::Head } else { Sound::Hit });
            }
            return;
        }
        if ally.is_none() && !kind.wild() && kind != Kind::Santa {
            self.kill_bonus(head);
        }
        self.finish_kill(w, id, head, stealth, false);
    }
    pub(super) fn finish_kill(&mut self, w: &World, id: usize, head: bool, stealth: bool, predation: bool) {
        let a = &self.actors[id];
        let (kind, center, group) = (a.kind, a.center(), a.group);
        let (base, scrap) = a.reward();
        let force = a.force();
        if kind == Kind::Santa {
            self.expose(w, id);
            return;
        }
        if kind == Kind::Powderman {
            let keg = center - Vec3::Y * 0.36;
            self.projectiles.push(Projectile {
                kind: Missile::Grenade,
                pos: keg,
                velocity: Vec3::ZERO,
                life: 1.08,
                damage: 184. * force,
                radius: 7.91,
            });
            self.sound(Sound::Click, keg);
            self.burst(keg, vec3(3.1, 0.71, 0.042), 21, 0.136, 3.11);
        }
        self.drop_weapon(id);
        self.cue(Sound::Kill);
        if !kind.wild() {
            self.run.stats.slain += 1;
            if head {
                self.run.stats.headshots += 1;
            }
            if stealth {
                self.run.stats.stealth += 1;
            }
            self.burst(center, vec3(0.4, 0.89, 0.77), 18, 0.082, 3.71);
        }
        if kind == Kind::Revenant(Biome::Bloom) {
            self.spores(w, center.flat(), force, 2);
        }
        let first = if let Kind::Revenant(b) = kind {
            let n = &mut self.run.stats.revenants[b as usize];
            *n = n.saturating_add(1);
            *n == 1
        } else {
            false
        };
        let xp = base
            + if head { 9 } else { 0 }
            + if stealth { 12 } else { 0 }
            + if first { FIRST_KILL_XP } else { 0 };
        self.run.scrap += scrap;
        self.xp(xp);
        if first {
            self.message(format!("First {} slain    /    +{xp} XP", kind.name()));
            self.save_due = true;
        } else if kind.wild() {
            self.message(format!("{} down    /    [{{use}}] dress the kill", self.actors[id].name()));
        } else {
            let label = if self.actors[id].hal {
                "Hal is at rest"
            } else if predation {
                "Beast kill"
            } else if head {
                "Headshot"
            } else if stealth {
                "Silent kill"
            } else {
                kind.name()
            };
            self.message(format!("{label}    +{xp} XP"));
        }
        if matches!(group, Group::Guard(_) | Group::Reserve(_)) {
            self.run.dead.insert(id);
        }
        if let Group::Ambush(index) = group {
            self.raider_down(index);
        }
        if let Group::Escort(r, j) = group {
            self.escort_fell(r, j);
        }
        if let Group::Detail(id, member) = group {
            self.quest_kill(w, id, member);
        }
        if let Some(i) = group.site() {
            if kind.boss() {
                self.liberate(i);
            } else if self.remaining(i) == 0 && SITES[i].kind == SiteKind::Town {
                self.alarm[i] = 0.;
                self.alarm_town = None;
                self.announce("Garrison fallen", "APPROACH THE SOUL BELL     /     PRESS {use} TO SEVER");
            }
        }
    }
    pub fn noise(&mut self, p: Vec2, radius: f32) {
        for &id in &self.active {
            let a = &mut self.actors[id];
            if a.alive() && a.pos.flat().distance_squared(p) < radius * radius {
                a.wake(p);
            }
        }
    }
    fn reload(&mut self) {
        let id = self.run.weapon();
        let can = self.run.mag[id] < self.run.issued(id).mag && (self.run.spare[id] > 0 || id == PISTOL);
        if self.hands.reload <= 0. && can {
            self.hands.reload = self.run.load_time();
            self.cue(Sound::Reload);
        }
    }
    fn medkit(&mut self) {
        if self.run.kits == 0 {
            self.message("No medkits    /    find a chest or cook at a fire");
            return;
        }
        if self.run.hp >= self.run.max_hp() {
            self.message("Already at full health");
            return;
        }
        self.run.kits -= 1;
        let amount = if self.run.has(Skill::Medicine) { 90. } else { 55. };
        self.run.hp = (self.run.hp + amount + self.run.suit().healing).min(self.run.max_hp());
        self.hands.heal = 0.71;
        self.hands.cooldown = 0.67;
        self.hurt = 0.;
        self.cue(Sound::Heal);
    }
    fn stab(&mut self, w: &World) {
        self.hands.melee = 0.48;
        self.hands.cooldown = 0.52;
        self.hands.reload = 0.;
        self.cue(Sound::Knife);
        let eye = self.eye();
        let dir = self.direction();
        let best = self
            .active
            .iter()
            .copied()
            .filter(|&i| {
                let a = &self.actors[i];
                let v = a.center() - eye;
                self.alive(i)
                    && v.length() < 2.88 + a.radius()
                    && v.normalize_or_zero().dot(dir) > 0.48
                    && w.visible(eye, a.center())
            })
            .min_by(|&a, &b| {
                self.actors[a].pos.distance_squared(eye).total_cmp(&self.actors[b].pos.distance_squared(eye))
            });
        if let Some(i) = best {
            let a = &self.actors[i];
            let amount = if !a.aware() && !a.kind.boss() { 360. } else { 87. };
            self.hit_actor(w, i, amount * self.run.growth().damage, false, a.center());
        }
    }
    pub fn grenade(&self, w: &World) -> Projectile {
        let eye = self.eye();
        let dir = self.direction();
        let hand = heading(self.run.yaw).perp().at(-0.19) * 0.32 + dir * 0.55 - Vec3::Y * 0.18;
        // Cast from the right hand. Stop short of nearby walls instead of
        // spawning a grenade on their far side when peeking out of cover.
        let ray = hand.normalize();
        let offset = ray * (w.ray(eye, ray, hand.length()) - 0.035).max(0.);
        Projectile {
            kind: Missile::Grenade,
            pos: eye + offset,
            velocity: dir * 25. + Vec3::Y * 4.6 - offset,
            life: 1.82,
            damage: 223. * self.run.growth().damage * self.run.ordnance(),
            radius: self.run.blast_size() * if self.run.has(Skill::Saboteur) { 10.6 } else { 7.4 },
        }
    }
    pub fn throwable(&self, w: &World) -> Projectile {
        let mut p = self.grenade(w);
        if self.hands.object != Throwable::Grenade {
            let bait = self.hands.object == Throwable::Bait;
            p.kind = if bait { Missile::Bait } else { Missile::Stone };
            p.velocity *= if bait { 0.87 } else { 0.93 };
            p.life = 3.2;
            p.damage = 0.;
            p.radius = 0.;
        }
        p
    }
    pub fn weapons(&mut self, w: &World, input: Controls, dt: f32) {
        let h = &mut self.hands;
        let before = h.throw;
        for time in [&mut h.cooldown, &mut h.flash, &mut h.melee, &mut h.switching, &mut h.heal, &mut h.throw] {
            decay(time, dt);
        }
        h.recoil *= (-dt * 8.8).exp();
        h.kick *= (-dt * 13.1).exp();
        if !input.fire || input.shot {
            h.wait_for_release = false;
        }
        self.machine_guns(w, input, dt);
        let h = &mut self.hands;
        if self.motion.mounted || self.motion.gliding {
            h.laser = None;
            h.scoping = false;
            h.throw = 0.;
            h.ads = 0.;
            h.focus = 0.;
            if input.beacon {
                self.message("Use the laser beacon on foot");
            }
            return;
        }
        if before > 0. {
            // Holding G stops at the pin until released. The grenade belongs
            // to the inventory until it actually leaves the player's hand.
            let held = match h.object {
                Throwable::Bait => input.hold_bait,
                Throwable::Grenade => input.hold_grenade,
                Throwable::Stone => input.hold_stone,
            };
            if before >= PIN && held {
                h.throw = h.throw.max(PIN);
            }
            h.cooldown = h.cooldown.max(h.throw);
            h.scoping = false;
            h.focus = 0.;
            h.ads *= (-dt * 19.).exp();
            if before > RELEASE && h.throw <= RELEASE {
                let supply = match h.object {
                    Throwable::Bait => Some(&mut self.run.meat),
                    Throwable::Grenade => Some(&mut self.run.grenades),
                    Throwable::Stone => None,
                };
                if let Some(count) = supply {
                    if *count == 0 {
                        return;
                    }
                    *count -= 1;
                }
                self.projectiles.push(self.throwable(w));
                self.cue(Sound::Knife);
            }
            return;
        }
        if self.beacon(w, input) {
            return;
        }
        if let Some(n) = input.select.or_else(|| self.run.cycle_weapon(input.scroll))
            && self.run.slots.get(n).is_some_and(Option::is_some)
            && self.run.selected != n
        {
            self.run.selected = n;
            self.weapon_changed();
            self.cue(Sound::Click);
        }
        let id = self.run.weapon();
        let gun = self.run.gun();
        if self.hands.reload > 0. {
            decay(&mut self.hands.reload, dt);
            if self.hands.reload <= 0. {
                self.run.reload_mag();
                self.cue(Sound::Click);
            }
        }
        let blocked = self.hands.reload > 0.
            || self.hands.melee > 0.
            || self.hands.switching > 0.
            || self.hands.heal > 0.
            || self.hands.throw > 0.;
        self.hands.scoping = input.scope && !blocked;
        let aim = input.aim && !input.scope && !blocked && !self.motion.sprint;
        let t = 1. - (-dt * 19.).exp();
        self.hands.ads = mix(self.hands.ads, if aim { 1. } else { 0. }, t);
        self.hands.focus = mix(self.hands.focus, if self.hands.scoping { 1. } else { 0. }, t);
        if self.hands.scoping {
            let eye = self.eye();
            let dir = self.direction();
            for &i in &self.active {
                let a = &mut self.actors[i];
                let delta = a.center() - eye;
                if a.alive()
                    && delta.length_squared() < SIGHT_RANGE * SIGHT_RANGE
                    && delta.normalize_or_zero().dot(dir) > 0.989
                    && w.visible(eye, a.head())
                {
                    a.tagged = 46.;
                }
            }
            return;
        }
        if input.heal && self.hands.heal <= 0. {
            self.medkit();
            return;
        }
        if input.melee && self.hands.cooldown <= 0. {
            self.stab(w);
            return;
        }
        if (input.grenade || input.bait || input.stone) && self.hands.cooldown <= 0. {
            self.hands.object = if input.stone {
                Throwable::Stone
            } else if input.bait {
                Throwable::Bait
            } else {
                Throwable::Grenade
            };
            if input.stone || if input.bait { self.run.meat > 0 } else { self.run.grenades > 0 } {
                self.hands.reload = 0.;
                self.hands.throw = THROW_TIME;
                self.hands.cooldown = THROW_TIME;
                self.cue(Sound::Click);
            } else {
                self.message(if input.bait {
                    "No meat for bait    /    hunt wild game"
                } else {
                    "Out of grenades"
                });
            }
            return;
        }
        if input.reload || (self.run.mag[id] == 0 && self.hands.cooldown < 0.27) {
            self.reload();
        }
        let firing = !self.hands.wait_for_release && (input.shot || input.fire && gun.automatic());
        if firing && !blocked && self.hands.cooldown <= 0. && self.hands.reload <= 0. {
            if self.run.mag[id] == 0 {
                self.cue(Sound::Click);
                self.message("Empty    /    switch weapons or find supplies");
                self.hands.cooldown = 0.31;
            } else {
                self.fire(w, id, gun);
            }
        }
    }
    fn fire(&mut self, w: &World, id: usize, gun: Weapon) {
        let o = self.eye();
        let dir = self.direction();
        let right = heading(self.run.yaw).perp().at(0.);
        let up = right.cross(dir);
        let start = o + dir * 0.68 + right * (0.15 * (1. - self.hands.ads)) - up * 0.117;
        self.run.mag[id] -= 1;
        self.hands.cooldown = gun.delay;
        self.hands.kick = (self.hands.kick + gun.recoil()).min(1.6);
        self.hands.flash = if gun.quiet() { 0. } else { 0.071 };
        let spread = gun.cone(self.hands.ads) * (1. + self.motion.sway * 0.48 - 0.24 * self.motion.crouch);
        self.cue(Sound::Shot(if gun.kit == Kit::Hush { Style::Pistol } else { gun.style }));
        if !matches!(gun.style, Style::Bow | Style::Crossbow | Style::Launcher | Style::Revolver) {
            // Cosmetics use a local seed. Ejecting brass cannot change a
            // pellet spread, a loot roll or how an enemy decides to move.
            let mut r = Rng::new(self.step.wrapping_add(self.run.mag[id] as u32));
            let port = o + dir * 0.58 + right * (0.261 - 0.20 * self.hands.ads) - up * 0.114;
            let velocity = right * r.range(1.26, 2.34) + up * r.range(1.07, 1.83) - dir * 0.27
                + self.motion.velocity * 0.51;
            self.casings.push_back(Casing {
                pos: port,
                velocity,
                axis: dir,
                spin: r.range(27., 48.),
                shell: gun.pellets > 1,
                landed: false,
                age: 0.,
            });
            if self.casings.len() > 54 {
                self.casings.pop_front();
            }
        }
        let damage = gun.damage * if self.dead_calm() { 1.6 } else { 1. };
        let color = match gun.style {
            Style::Frost => vec3(0.23, 1.84, 3.4),
            Style::Arc => vec3(0.93, 0.42, 4.),
            Style::Fire => vec3(4., 0.51, 0.03),
            _ => vec3(2.2, 1.01, 0.29),
        };
        if gun.style == Style::Launcher {
            self.projectiles.push(Projectile {
                kind: Missile::Shell,
                pos: o,
                velocity: dir * 64.,
                life: 4.3,
                damage,
                radius: if self.run.has(Skill::Saboteur) { 11.6 } else { 8.6 }
                    * if gun.kit == Kit::Shrapnel { 1.35 } else { 1. }
                    * self.run.blast_size(),
            });
        } else {
            for pellet in 0..gun.pellets {
                let f = if pellet == 0 && self.hands.ads > 0.7 { Vec2::ZERO } else { self.rng.offset(spread) };
                let ray = (dir + right * f.x + up * f.y).normalize();
                let end = self.round(w, o, ray, gun, damage);
                if pellet < 3 {
                    self.traces.push(Trace {
                        a: start,
                        b: end,
                        color,
                        life: if gun.quiet() { 0.039 } else { 0.067 },
                    });
                }
            }
        }
        if gun.style == Style::Bow && self.rng.unit() < 0.56 {
            self.run.spare[id] = (self.run.spare[id] + 1).min(self.run.capacity(id));
        }
        let radius = if gun.quiet() { 4. } else { 86. };
        self.noise(o.flat(), radius);
        self.hands.recoil = (self.hands.recoil + gun.kick * mix(1., 0.54, self.hands.ads)).min(0.081);
        self.run.yaw += self.rng.range(-0.23, 0.23) * gun.kick;
    }
    pub(super) fn round(&mut self, w: &World, o: Vec3, dir: Vec3, gun: Weapon, damage: f32) -> Vec3 {
        let max = w.ray(o, dir, gun.range());
        let mut stop = max;
        let mut target = None;
        for (i, pt) in w.near_points(o.flat(), max + 1.) {
            if self.run.used.contains(&i) {
                continue;
            }
            let (hit, r, h) = match pt.kind {
                PointKind::Barrel => (Hit::Keg(i), 0.63, 0.63),
                PointKind::Alarm(s) if !self.run.free[s] => (Hit::Wire(i, s), 0.65, 1.46),
                PointKind::Quest(id) if job(id).kind == Errand::Sever => (Hit::Binding(i), 0.68, 1.42),
                _ => continue,
            };
            // Either the red wire at hand height or its flashing beacon
            // can be shot off. Both disable the same reinforcement timer.
            if let Hit::Wire(..) = hit
                && let Some(t) = ray_sphere(o, dir, pt.pos + Vec3::Y * 4.26, 0.58)
                && t < stop
            {
                target = Some(hit);
                stop = t;
            }
            if let Some(t) = ray_sphere(o, dir, pt.pos + Vec3::Y * h, r)
                && t < stop
            {
                target = Some(hit);
                stop = t;
            }
        }
        if self.run.heart.is_some()
            && let Some(t) = ray_sphere(o, dir, heart_pos(w), HEART_RADIUS)
            && t < stop
        {
            target = Some(Hit::Heart);
            stop = t;
        }
        if let Some((t, r, lamp)) = self.tithe_hit(w, o, dir, stop) {
            stop = t;
            target = Some(Hit::Tithe(r, lamp));
        }
        let mut hits = vec![];
        for &i in &self.active {
            let a = &self.actors[i];
            if !self.alive(i) || a.pos.distance_squared(o) > (stop + 5.).powi(2) {
                continue;
            }
            if let Some((t, head)) = a.ray(o, dir)
                && t < stop
            {
                hits.push((t, i, head));
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(&(t, i, head)) = hits.first() {
            target = Some(Hit::Actor(i, head));
            stop = t;
        }
        let p = o + dir * stop;
        match target {
            Some(Hit::Actor(i, head)) => {
                let falloff = match gun.style {
                    _ if gun.pellets > 1 => 1. - 0.72 * smooth(12., 62., stop),
                    Style::Smg => 1. - 0.64 * smooth(21., 90., stop),
                    Style::Pistol if gun.sidearm == Some(Class::Marksman) => {
                        1. - 0.42 * smooth(55., 146., stop)
                    }
                    Style::Pistol => 1. - 0.54 * smooth(29., 98., stop),
                    _ => 1.,
                };
                let a = &self.actors[i];
                let shield = a.kind == Kind::Rimeguard
                    && !self.dead_calm()
                    && !head
                    && gun.style != Style::Crossbow
                    && heading(a.yaw).dot(dir.flat().normalize_or_zero()) < -0.47;
                if shield {
                    if self.deflected <= 0. {
                        self.sound(Sound::Brass, p);
                    }
                    self.burst(p, vec3(0.11, 1.14, 3.61), 4, 0.09, 3.38);
                    self.deflected = 0.345;
                } else {
                    self.deflected = 0.;
                }
                let falloff = if shield { falloff * 0.184 } else { falloff };
                let absorbed = self.warded(i);
                self.hit_actor(w, i, damage * falloff, head, p);
                if absorbed || shield {
                    return p;
                }
                if gun.kit == Kit::Kindling {
                    let a = &mut self.actors[i];
                    if a.burn <= 0. {
                        a.burn_tick = 0.;
                    }
                    a.burn = a.burn.max(2.);
                }
                match gun.style {
                    Style::Frost => self.actors[i].slow = 2.2,
                    Style::Fire => {
                        let a = &mut self.actors[i];
                        if a.burn <= 0. {
                            a.burn_tick = 0.;
                        }
                        a.burn = 3.8;
                    }
                    Style::Crossbow => {
                        for (t, j, h) in hits.iter().skip(1).take(3).copied() {
                            self.hit_actor(w, j, damage * 0.87, h, o + dir * t);
                        }
                    }
                    Style::Arc => {
                        let mut n = 0;
                        for k in 0..self.active.len() {
                            let j = self.active[k];
                            let a = &self.actors[j];
                            if j != i
                                && self.alive(j)
                                && !a.kind.wild()
                                && p.distance_squared(a.center()) < 169.
                                && w.visible(p, a.center())
                            {
                                let q = a.center();
                                self.traces.push(Trace { a: p, b: q, color: vec3(0.9, 0.37, 4.), life: 0.18 });
                                self.hit_actor(w, j, damage * 0.69, false, q);
                                n += 1;
                                if n == 3 {
                                    break;
                                }
                            }
                        }
                    }
                    _ => (),
                }
            }
            Some(Hit::Tithe(r, lamp)) => self.hit_tithe(w, r, damage * if lamp { 3. } else { 1. }),
            Some(Hit::Heart) => self.strike_heart(w, damage),
            Some(Hit::Wire(i, s)) => self.cut_alarm(s, i),
            Some(Hit::Binding(i)) => self.take_quest_point(w, i),
            Some(Hit::Keg(id)) => {
                self.run.used.insert(id);
                self.blast(w, w.points[id].pos + Vec3::Y * 0.68, 8.6, 227., true);
            }
            None if stop < gun.range() - 0.02 => {
                self.burst(p, vec3(0.85, 0.7, 0.49), 3, 0.036, 2.4);
                if gun.pellets == 1 {
                    self.sound(Sound::Impact, p);
                }
            }
            _ => (),
        }
        p
    }
    fn blast(&mut self, w: &World, p: Vec3, radius: f32, damage: f32, friendly: bool) {
        self.sound(Sound::Boom, p);
        self.burst(p, vec3(4.3, 0.82, 0.083), 48, 0.46, 9.);
        self.burst(p, vec3(4.8, 1.34, 0.24), 26, 0.063, 16.);
        let player = self.run.pos + Vec3::Y * 0.91;
        let d = player.distance(p);
        self.shake = self.shake.max(0.31 * (1. - smooth(0., 25., d)));
        if d < radius && w.visible(p, player) {
            let fraction = 1. - d / radius;
            self.damage(damage * fraction * if friendly { 0.31 } else { 1. }, p, "An explosion");
        }
        if !friendly {
            let allies: Vec<_> = self.allies().collect();
            for (ally, pos) in allies {
                let center = pos + Vec3::Y * 0.93;
                let d = p.distance(center);
                if d < radius && w.visible(p, center) {
                    self.hurt_ally(ally, damage * (1. - d / radius));
                }
            }
        }
        if friendly {
            if self.run.heart.is_some() {
                let heart = heart_pos(w);
                let dist = p.distance(heart);
                if dist < radius && w.visible(p, heart) {
                    self.strike_heart(w, damage * (1. - 0.71 * dist / radius));
                }
            }
            for k in 0..self.active.len() {
                let id = self.active[k];
                let q = self.actors[id].center();
                let d = p.distance(q);
                if self.alive(id) && d < radius && w.visible(p, q) {
                    self.hit_actor(w, id, damage * (1. - 0.81 * d / radius), false, q);
                }
            }
            for r in 0..4 {
                let haul = &self.run.tithes[r];
                let q = haul.pos + Vec3::Y * 1.12;
                let d = p.distance(q);
                if haul.moving() && d < radius && w.visible(p, q) {
                    self.hit_tithe(w, r, damage * (1. - 0.81 * d / radius));
                }
            }
            for (id, pt) in w.near_points(p.flat(), radius * 0.8) {
                // Objects in the crypt can share the blast's map position
                // while separated by more than ten metres of stone.
                if self.run.used.contains(&id) || p.distance_squared(pt.pos + Vec3::Y) > radius * radius {
                    continue;
                }
                match pt.kind {
                    PointKind::Quest(j)
                        if job(j).kind == Errand::Sever && w.visible(p, pt.pos + Vec3::Y * 1.42) =>
                    {
                        self.take_quest_point(w, id)
                    }
                    PointKind::Barrel if w.visible(p, pt.pos + Vec3::Y * 0.68) => {
                        self.run.used.insert(id);
                        self.projectiles.push(Projectile {
                            kind: Missile::Grenade,
                            pos: pt.pos + Vec3::Y * 0.68,
                            velocity: Vec3::ZERO,
                            life: 0.12,
                            damage: 220.,
                            radius: 8.,
                        });
                    }
                    PointKind::Alarm(site) => self.cut_alarm(site, id),
                    _ => (),
                }
            }
        }
        self.noise(p.flat(), 113.);
    }
    fn eject(&mut self, w: &World, dt: f32) {
        let mut clink = None;
        for c in &mut self.casings {
            c.age += dt;
            if c.spin == 0. {
                continue;
            }
            c.velocity.y -= 9.81 * dt;
            c.pos += c.velocity * dt;
            let surface = w.height(c.pos.flat()) + 0.017;
            if c.pos.y <= surface {
                c.pos.y = surface;
                if c.landed {
                    c.spin = 0.;
                    c.axis = c.axis.flat().normalize_or(Vec2::X).at(0.);
                } else {
                    c.landed = true;
                    c.velocity *= 0.28;
                    c.velocity.y = c.velocity.y.abs();
                    c.spin *= 0.37;
                    clink = Some(c.pos);
                }
            }
        }
        if let Some(p) = clink
            && p.distance(self.eye()) < 8.
        {
            self.sound(Sound::Brass, p);
        }
        while self.casings.front().is_some_and(|c| c.age > 8.) {
            self.casings.pop_front();
        }
    }
    pub fn physics(&mut self, w: &World, dt: f32) {
        self.eject(w, dt);
        for p in &mut self.particles {
            p.life -= dt;
            p.velocity.y -= p.gravity * dt;
            p.pos += p.velocity * dt;
        }
        self.particles.retain(|p| p.life > 0.);
        for v in &mut self.traces {
            v.life -= dt;
        }
        self.traces.retain(|v| v.life > 0.);
        for idx in (0..self.hazards.len()).rev() {
            self.hazards[idx].remaining -= dt;
            if self.hazards[idx].remaining <= 0. {
                let h = self.hazards.swap_remove(idx);
                if h.element == Element::Spores {
                    self.spore_pulse(w, &h);
                    continue;
                }
                if h.element == Element::Ice && h.pos.distance(self.run.pos) < h.radius {
                    self.motion.slowing = 2.1;
                }
                self.blast(w, h.pos + Vec3::Y * 0.81, h.radius, h.damage, false);
            }
        }
        for i in (0..self.projectiles.len()).rev() {
            if i >= self.projectiles.len() {
                continue;
            }
            let mut bolt = self.projectiles.swap_remove(i);
            let bait = bolt.kind == Missile::Bait;
            let stone = bolt.kind == Missile::Stone;
            let grenade = bolt.kind == Missile::Grenade;
            let shell = bolt.kind == Missile::Shell;
            bolt.life -= dt;
            if grenade || bait || stone {
                bolt.velocity.y -= GRENADE_GRAVITY * dt;
            }
            let delta = bolt.velocity * dt;
            let ray = delta.normalize_or_zero();
            let range = delta.length();
            let mut stop = w.ray(bolt.pos, ray, range);
            let mut contact = false;
            let mut ally_hit = None;
            if shell {
                if let Some((t, ..)) = self.tithe_hit(w, bolt.pos, ray, stop) {
                    stop = t;
                    contact = true;
                }
                for &id in &self.active {
                    let a = &self.actors[id];
                    if self.alive(id)
                        && let Some((t, _)) = a.ray(bolt.pos, ray)
                        && t <= stop
                    {
                        stop = t;
                        contact = true;
                    }
                }
            } else if !grenade && !bait && !stone {
                for (ally, pos) in self.allies() {
                    for height in [0.34, 0.93, 1.41] {
                        if let Some(t) =
                            ray_sphere(bolt.pos, ray, pos + Vec3::Y * height, 0.38 + bolt.radius.min(0.24))
                            && t <= stop
                        {
                            contact = true;
                            ally_hit = Some(ally);
                            stop = t;
                        }
                    }
                }
                let h = self.standing_eye();
                for y in [0.28, h * 0.54, h * 0.88] {
                    let center = self.run.pos + Vec3::Y * y;
                    if let Some(t) = ray_sphere(bolt.pos, ray, center, 0.44 + bolt.radius.min(0.24))
                        && t <= stop
                    {
                        contact = true;
                        ally_hit = None;
                        stop = t;
                    }
                }
            }
            let wall = stop < range - 0.00001;
            bolt.pos += ray * (if wall { (stop - 0.035).max(0.) } else { stop });
            if bait && wall && bolt.pos.y > w.height(bolt.pos.flat()) + 0.31 {
                // A throw into a tree or wall drops down on the near side.
                bolt.pos += Vec3::Y * 0.007;
                let q = w.slide(bolt.pos.flat(), bolt.pos.y, 0.21);
                bolt.pos = q.at(bolt.pos.y);
                bolt.velocity = Vec3::Y * bolt.velocity.y.min(0.);
                if bolt.life > 0. {
                    self.projectiles.push(bolt);
                    continue;
                }
            }
            if wall && grenade {
                let ground = w.height(bolt.pos.flat());
                if bolt.pos.y - ground < 0.19 {
                    bolt.pos.y = ground + 0.127;
                    bolt.velocity *= 0.52;
                    bolt.velocity.y = bolt.velocity.y.abs() * 0.81;
                } else {
                    bolt.velocity *= -0.32;
                }
            }
            let done = contact || bolt.life <= 0. || (wall && !grenade);
            if done {
                if stone {
                    self.distract(w, bolt.pos);
                } else if bait {
                    self.place_bait(w, bolt.pos);
                } else if shell || grenade {
                    self.blast(w, bolt.pos + Vec3::Y * 0.19, bolt.radius, bolt.damage, true);
                } else if bolt.radius > 0.9 {
                    self.blast(w, bolt.pos, bolt.radius, bolt.damage, false);
                } else if let Some(ally) = ally_hit {
                    self.hurt_ally(ally, bolt.damage);
                } else if contact {
                    if bolt.kind == Missile::Ice {
                        self.motion.slowing = 1.35;
                    }
                    if self.motion.shield <= 0. {
                        if bolt.kind == Missile::Harpoon && !self.motion.mounted && !self.motion.gliding {
                            self.motion.velocity -= bolt.velocity.flat().normalize_or_zero().at(0.) * 37.;
                            self.motion.slowing = 0.62;
                            self.message("Harpooned");
                        } else if bolt.kind == Missile::Chime {
                            self.motion.stamina = 0.;
                            self.message("Hush bell    /    Stamina drained");
                        }
                    }
                    self.damage(bolt.damage, bolt.pos - bolt.velocity * 0.17, "The Hollow King's army");
                } else {
                    self.burst(bolt.pos, vec3(1.33, 0.47, 0.17), 4, 0.046, 2.);
                }
            } else {
                if self.step.is_multiple_of(3)
                    && matches!(bolt.kind, Missile::Shell | Missile::Hex | Missile::Ember | Missile::Ice)
                {
                    self.burst(
                        bolt.pos,
                        if bolt.kind == Missile::Ice { vec3(0.15, 1.04, 2.6) } else { vec3(3.5, 0.19, 0.048) },
                        1,
                        0.114,
                        0.88,
                    );
                }
                self.projectiles.push(bolt);
            }
        }
    }
}

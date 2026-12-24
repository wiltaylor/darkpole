use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
impl Game {
    pub(super) fn toggle_sled(&mut self, w: &World) {
        if self.motion.air {
            self.message("Land before calling the sled");
            return;
        }
        if self.motion.mounted {
            let side = heading(self.run.yaw).perp();
            self.park(self.run.pos, self.run.yaw);
            let p = self.run.pos.flat();
            for q in [p - side * 1.52, p + side * 1.52, p + heading(self.run.yaw) * 2.3] {
                if w.clear(q, 0.49) && w.sight(p, q) {
                    self.run.pos = w.ground(q);
                    break;
                }
            }
            self.motion.velocity *= 0.17;
        } else {
            if w.dungeon_at(self.run.pos).is_some() {
                self.message("Return to the snow to call your sled");
                return;
            }
            if let Some(Interaction::Drive(id)) = self.interaction(w) {
                self.drive_machine(w, id);
                return;
            }
            if !w.clear(self.run.pos.flat(), 0.76) || self.run.pos.y - w.height(self.run.pos.flat()) > 1. {
                self.message("Find open ground to mount");
                return;
            }
            self.motion.mounted = true;
            self.motion.parked = None;
            self.hands = Hands::default();
            self.message("Iron sled    /    {look} to steer    /    {crouch} to brake");
        }
        self.cue(Sound::Click);
    }
    pub fn movement(&mut self, w: &World, input: Controls, dt: f32) {
        if input.mount {
            self.toggle_sled(w);
        }
        let machine = self.motion.mounted && self.run.driving().is_some();
        let mut look_delta = input.look / self.zoom().powf(0.82);
        if machine {
            // Carve with the keys or left thumbstick. Reverse steering
            // follows the ski angle, and mouse look still sets the heading.
            let direction = if input.movement.y < -0.1 { -1. } else { 1. };
            look_delta.x += input.movement.x * direction * (2.17 - self.speed().min(59.) * 0.014) * dt;
        }
        self.run.yaw = wrap(self.run.yaw + look_delta.x);
        self.run.pitch = (self.run.pitch - look_delta.y).clamp(-FRAC_PI_2 + 0.075, FRAC_PI_2 - 0.105);
        self.hands.sway = (self.hands.sway * (-dt * 9.).exp() + look_delta * 0.17)
            .clamp(Vec2::splat(-0.036), Vec2::splat(0.036));
        let m = &mut self.motion;
        let mounted = m.mounted;
        decay(&mut m.collision, dt);
        let p = self.run.pos.flat();
        let forward = heading(self.run.yaw);
        let side = forward.perp();
        let raw = input.movement.clamp_length_max(1.);
        let wish = forward * raw.y + side * raw.x;
        let crouching = input.crouch && !m.gliding && !mounted;
        if crouching && m.sprint && m.crouch < 0.08 && !m.air && m.velocity.flat().length() > 6.6 {
            m.slide = 1.;
        }
        decay(&mut m.slide, dt * 1.22);
        if !crouching {
            m.slide = 0.;
        }
        m.crouch = mix(m.crouch, if crouching { 1. } else { 0. }, 1. - (-dt * 15.).exp());
        m.sprint = input.sprint
            && !crouching
            && (mounted || (!input.aim && !input.fire && !input.scope && self.hands.laser.is_none()))
            && raw.y > 0.1
            && (m.stamina > if m.sprint { 0.2 } else { 14. } || mounted || self.run.tea > 0.);
        let runner = self.run.has(Skill::Runner);
        let suit = self.run.suit();
        if m.sprint && !mounted && !m.gliding && self.run.tea <= 0. {
            m.stamina = (m.stamina - dt * suit.stamina_cost * if runner { 5.4 } else { 10.8 }).max(0.);
        } else {
            m.stamina = (m.stamina + dt * 16.1).min(100.);
        }
        if input.jump && !mounted {
            if !m.air {
                m.velocity.y = 7.5;
                m.air = true;
                m.slide = 0.;
            } else if m.gliding {
                m.gliding = false;
            } else if self.run.pos.y > w.height(p) + 2.65 {
                m.gliding = true;
            }
        }
        if m.gliding {
            m.sprint = input.sprint;
        }
        let ice = w.terrain.features(p).y;
        let speed = if machine {
            if m.sprint { 59. } else { 35. }
        } else if mounted {
            if m.sprint { 53. } else { 32. }
        } else if m.gliding {
            if m.sprint { 41. } else { 22. }
        } else if m.sprint {
            (if runner { 11.8 } else { 9.62 }) * suit.sprint
        } else if crouching {
            if self.run.has(Skill::Prowler) { 4.86 } else { 3.02 }
        } else if input.aim || input.scope {
            if self.run.class == Class::Soldier { 3.864 } else { 3.22 }
        } else {
            5.62
        };
        let speed = speed * if self.run.trophy(0) && !mounted && (m.sprint || m.gliding) { 1.12 } else { 1. };
        let speed = speed * if mounted || m.gliding { 1. } else { suit.foot_speed };
        let speed = speed * if m.slowing > 0. { 0.54 } else { 1. };
        let mut target = wish * speed;
        if machine {
            target = forward * speed * raw.y.max(-0.38);
            if input.crouch {
                target = Vec2::ZERO;
            }
        } else if mounted {
            target = forward * speed * raw.y.max(-0.46) + side * raw.x * 12.4;
            if input.crouch {
                target *= 0.28;
            }
        }
        if m.gliding {
            target = (forward + wish * 0.65).normalize_or_zero() * speed;
        }
        if m.slide > 0. {
            target = m.velocity.flat().normalize_or_zero() * (5.22 + m.slide * 7.6);
        }
        let acceleration = if machine {
            if input.crouch {
                10.
            } else if raw.y.abs() < 0.03 {
                3.25
            } else {
                2.98
            }
        } else if mounted {
            if raw == Vec2::ZERO { 4.5 } else { 2.25 }
        } else if m.air && !m.gliding {
            3.7
        } else if m.gliding {
            2.91
        } else {
            18. - ice * 12.
        };
        let mut velocity = m.velocity.flat().lerp(target, 1. - (-acceleration * dt).exp());
        if !mounted && !m.air {
            let slope = w.terrain.slope(p);
            let uphill = slope.dot(velocity.normalize_or_zero());
            if uphill > 0.3 {
                velocity *= 1. / (1. + (uphill - 0.3) * 0.53);
            }
        }
        let r = if mounted { 0.74 } else { 0.42 };
        // Substep the sled separately so its boost cannot tunnel through trees.
        let displacement = velocity * dt;
        let steps = (displacement.length() / 0.31).ceil().max(1.) as usize;
        let mut q = p;
        let mut foot = self.run.pos.y;
        let mut impact = 0.;
        for _ in 0..steps {
            let next = q + displacement / steps as f32;
            let mut slid = w.slide(next, foot, r);
            if !mounted && self.dungeon.is_none() {
                let adjusted = self.run.avoid_machines(w, slid, foot, r);
                if adjusted != slid {
                    slid = w.slide(adjusted, foot, r);
                }
            }
            if (slid - next).length_squared() > 0.00001 {
                impact = velocity.length();
                let n = (slid - next).normalize_or_zero();
                velocity -= n * velocity.dot(n).min(0.);
            }
            // Continuous downhill terrain is not a ledge, even when a sled
            // covers several vertical metres per frame. Only fall when
            // walking off a raised solid such as a lookout platform.
            let elevated = foot > w.height(q) + 0.29;
            q = slid;
            if !m.air {
                let next_floor = w.floor(q, foot, r);
                if elevated && foot - next_floor > 0.55 {
                    m.air = true;
                } else {
                    foot = next_floor;
                }
            }
        }
        let floor = w.floor(q, foot, r);
        let mut sound = None;
        let mut fall = 0.;
        if m.air {
            let terminal = if m.gliding { if m.sprint { -15.2 } else { -3.24 } } else { -47. };
            m.velocity.y = (m.velocity.y - 20.4 * dt).max(terminal);
            foot += m.velocity.y * dt;
            if foot <= floor {
                if m.velocity.y < -17. && !m.gliding {
                    fall = (-m.velocity.y - 17.) * 3.5;
                }
                foot = floor;
                m.land = 1.;
                m.velocity.y = 0.;
                m.air = false;
                m.gliding = false;
                sound = Some(Sound::Land);
            }
        } else {
            if foot > floor + 0.35 {
                m.air = true;
            } else {
                foot = floor;
            }
        }
        m.velocity = velocity.at(m.velocity.y);
        self.run.pos = q.at(foot);
        let distance = q.distance(p);
        self.run.stats.metres += distance;
        decay(&mut m.land, dt * 4.);
        let walking = !m.air && !mounted && distance > 0.0001;
        let old = m.walk;
        if walking {
            m.walk += distance * if m.sprint { 1.86 } else { 2.38 };
        }
        let footstep = walking && (old / PI).floor() != (m.walk / PI).floor();
        if footstep && !crouching {
            sound = Some(if self.dungeon.is_some() {
                Sound::StoneStep
            } else if ice > 0.71 {
                Sound::IceStep
            } else {
                Sound::Step
            });
        }
        let amount = if walking { (velocity.length() / 6.).min(1.25) } else { 0. };
        m.sway = mix(m.sway, amount, 1. - (-dt * 12.).exp());
        m.bob = (m.walk * 2.).sin() * m.sway * 0.034;
        if mounted {
            m.bob = (self.run.seconds * 34.).sin() * 0.009 * (velocity.length() / 20.);
        }
        for track in &mut self.tracks {
            track.age += dt;
        }
        while self.tracks.len() >= 560 || self.tracks.front().is_some_and(|t| t.age > 29.) {
            self.tracks.pop_front();
        }
        if !m.air && (mounted || footstep) && ice < 0.91 && foot - w.height(q) < 0.18 && self.dungeon.is_none()
        {
            let dir = (q - p).normalize_or_zero();
            if mounted && distance > 0.0001 {
                // Sample by distance so boosted tracks stay continuous at low FPS.
                let mut a = if let Some(last) =
                    self.tracks.back().filter(|t| t.sled && t.p.distance_squared(q) < 3.24)
                {
                    last.p
                } else {
                    self.tracks.push_back(Track { p, forward: dir, age: 0., sled: true });
                    p
                };
                while q.distance_squared(a) >= 0.44 * 0.44 {
                    a += (q - a).normalize_or_zero() * 0.44;
                    self.tracks.push_back(Track { p: a, forward: dir, age: 0., sled: true });
                }
            } else if footstep {
                self.tracks.push_back(Track {
                    p: q + side * (m.walk.cos().signum() * 0.111),
                    forward,
                    age: 0.,
                    sled: false,
                });
            }
        }
        if let Some(s) = sound {
            self.cue(s);
        }
        if fall > 0. {
            self.damage(fall, self.run.pos, "A long fall");
        }
        if mounted && impact > 19. && self.shake < 0.07 {
            self.shake = 0.23;
            self.cue(Sound::Impact);
            self.motion.velocity *= 0.46;
        }
        if mounted && self.motion.collision <= 0. && self.speed() > 13. {
            self.ram(w, p, q);
        }
        if mounted && let Some(id) = w.dungeon_at(self.run.pos) {
            let loc = job(id).location;
            let machine = self.run.driving().is_some();
            // Leave the middle of the stair clear for the return trip
            // and for a rescued elf running out into the snow.
            self.park(w.ground(loc.at(-2.5, -4.1)), loc.yaw());
            self.motion.velocity *= 0.11;
            self.message(if machine {
                "Snowmobile parked at the entrance"
            } else {
                "Sled parked at the entrance"
            });
        }
        if q.abs().max_element() >= LIMIT - 3. && self.step.is_multiple_of(50) {
            self.message("Pack ice    /    turn back inland");
        }
    }

    /// Sweep the sled's nose over the whole step. A heavy target takes most
    /// of the momentum, preventing repeated contact damage while stationary.
    fn ram(&mut self, w: &World, from: Vec2, to: Vec2) {
        let speed = self.speed();
        let normal = self.motion.velocity.flat() / speed;
        let sweep = to + normal * 1.26 - from;
        for (r, s) in self.run.tithes.iter().enumerate() {
            if !s.moving() || (self.run.pos.y - s.pos.y).abs() > 1.8 {
                continue;
            }
            let delta = s.pos.flat() - from;
            let t = (delta.dot(sweep) / sweep.length_squared().max(0.001)).clamp(0., 1.);
            if (delta - sweep * t).length_squared() < 1.86 * 1.86 && w.visible(self.eye(), s.pos + Vec3::Y) {
                self.hit_tithe(w, r, (speed - 10.) * 6.25);
                self.motion.collision = 0.74;
                self.motion.velocity *= -0.122;
                self.shake = 0.41;
                self.cue(Sound::Impact);
                return;
            }
        }
        let mut first = 1.01;
        let mut struck = None;
        for &id in &self.active {
            let a = &self.actors[id];
            if !self.alive(id) || (a.pos.y - self.run.pos.y).abs() > 1.73 {
                continue;
            }
            let offset = a.pos.flat() - from;
            let t = (offset.dot(sweep) / sweep.length_squared().max(0.001)).clamp(0., 1.);
            let r = a.radius() + 0.69;
            if t < first && (offset - sweep * t).length_squared() < r * r && w.visible(self.eye(), a.center()) {
                first = t;
                struck = Some(id);
            }
        }
        let Some(id) = struck else { return };
        let a = &mut self.actors[id];
        let boss = a.kind.boss() || a.quarry().is_some();
        let heavy = boss || matches!(a.kind, Kind::Brute | Kind::Bear);
        let damage = if boss { 42. } else { (speed - 10.) * 5.74 };
        let pos = a.center();
        a.wake(from);
        if !boss {
            let mut p = a.pos;
            for _ in 0..8 {
                let next = w.slide(p.flat() + normal * 0.317, p.y, a.radius());
                p = w.ground(next);
            }
            a.pos = p;
        }
        self.hit_actor(w, id, damage, false, pos);
        if !boss {
            self.actors[id].stagger = 0.87;
        }
        self.noise(to, 67.);
        self.motion.collision = 0.56;
        self.motion.velocity *= if heavy { -0.12 } else { 0.54 };
        self.shake = if heavy { 0.46 } else { 0.29 };
        self.cue(Sound::Impact);
    }
}

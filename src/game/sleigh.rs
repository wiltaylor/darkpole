//! The Hollow King's procession commits to its lane when summoned. Both
//! the warning and swept contact use coordinates relative to that lane.
use super::*;

pub const HALF_LANE: f32 = 2.34;
const SPEED: f32 = 26.;
pub const LEAD: f32 = 32.;
const LENGTH: f32 = 9.6;
pub struct Procession {
    pub center: Vec2,
    pub forward: Vec2,
    pub time: f32,
    pub struck: bool,
}
impl Procession {
    pub fn new(center: Vec2, direction: Vec2) -> Self {
        Self { center, forward: direction.try_normalize().unwrap_or(Vec2::X), time: -1.21, struck: false }
    }
    pub fn offset(&self) -> f32 {
        self.time.max(0.) * SPEED - LEAD
    }
    pub fn lead(&self) -> Vec2 {
        self.center + self.forward * self.offset()
    }
    pub fn threatened(&self, p: Vec2) -> bool {
        let delta = p - self.center;
        self.forward.perp_dot(delta).abs() <= HALF_LANE
            && delta.dot(self.forward).abs() <= LEAD
            && delta.dot(self.forward) > self.offset() - LENGTH
    }
    pub fn time_to(&self, p: Vec2) -> f32 {
        ((p - self.center).dot(self.forward) + LEAD) / SPEED - self.time
    }
}
impl Game {
    pub fn call_sleigh(&mut self, from: Vec2) {
        let center = self.run.pos.flat();
        // The second call cuts across the player's bearing. The procession
        // is spectral and passes through the pillars of the citadel.
        let dir = (center - from).try_normalize().unwrap_or(Vec2::X);
        let path = Procession::new(center, if self.processions.is_empty() { dir } else { dir.perp() });
        self.processions.push(path);
        self.cue(Sound::Bells);
    }
    pub fn race_sleighs(&mut self, w: &World, dt: f32) {
        let p = self.run.pos.flat();
        let mut hit = None;
        let mut ring = None;
        for ride in &mut self.processions {
            let old = ride.time;
            ride.time += dt;
            if ride.time >= 0. && old < 0. {
                ring = Some(ride.lead());
            }
            if ride.struck || ride.time < 0. || !ride.threatened(p) {
                continue;
            }
            if ride.time_to(p) <= 0. && self.run.pos.y - w.height(p) < 2.66 {
                ride.struck = true;
                hit = Some(ride.forward);
            }
        }
        if let Some(q) = ring {
            self.sound(Sound::Howl, w.ground(q));
        }
        if let Some(d) = hit {
            self.damage(43., self.run.pos - d.at(0.) * 3., "The Black Sleigh");
            self.motion.velocity += d.at(0.) * 8.;
            self.motion.slowing = 0.8;
        }
        self.processions.retain(|ride| ride.offset() < LEAD + LENGTH + 3.);
    }
}

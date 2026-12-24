//! The fourth seal makes Santa mortal. His second life belongs to the bell.
//! Persist this short window so quitting cannot skip the last objective.
use super::*;
use serde::{Deserialize, Serialize};

pub const HEART_HP: f32 = 312.;
pub const HEART_TIME: f32 = 22.;
pub const HEART_RADIUS: f32 = 1.08;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Heart {
    pub remaining: f32,
    pub hp: f32,
}
pub fn heart_pos(w: &World) -> Vec3 {
    w.ground(SITES[CITADEL].pos) + Vec3::Y * 3.01
}
impl Game {
    pub(super) fn expose(&mut self, w: &World, id: usize) {
        let a = &mut self.actors[id];
        let origin = a.center();
        a.looted = true;
        a.hp = 0.;
        a.windup = 0.;
        a.charge = 0.;
        self.nearest_boss = None;
        self.run.heart = Some(Heart { remaining: HEART_TIME, hp: HEART_HP });
        self.run.waypoint = Some(Waypoint::Site(CITADEL));
        self.motion.shield = self.motion.shield.max(2.5);
        self.combat = 5.;
        self.processions.clear();
        self.hazards.clear();
        self.banner = None;
        self.dialogue = None;
        self.burst(origin, vec3(3.6, 0.08, 0.04), 105, 0.191, 6.72);
        self.burst(heart_pos(w), vec3(1.19, 0.51, 3.71), 95, 0.211, 8.31);
        self.cue(Sound::Bell);
        self.cue(Sound::Howl);
        self.save_due = true;
    }
    pub(super) fn return_king(&mut self, w: &World) {
        if self.run.heart.take().is_none() {
            return;
        }
        let Some(a) = self.actors.iter_mut().find(|a| a.kind == Kind::Santa) else { return };
        a.pos = w.ground(a.home);
        a.hp = a.max_hp() * 0.238;
        a.phase = 2;
        a.burn = 0.;
        a.slow = 0.;
        a.looted = false;
        a.death_age = 0.;
        a.enabled = true;
        a.cooldown = 1.23;
        a.route.clear();
        a.wake(self.run.pos.flat());
        self.burst(heart_pos(w), vec3(4.13, 0.08, 0.04), 87, 0.177, 8.3);
        self.cue(Sound::Boss);
        self.announce("The King rises", "SHATTER HIS HEART WHEN HE FALLS");
        self.search = 0.;
        self.save_due = true;
    }
    pub(super) fn heartbeat(&mut self, w: &World, dt: f32) {
        let Some(heart) = &mut self.run.heart else { return };
        self.combat = 5.;
        let last = heart.remaining;
        heart.remaining -= dt;
        let time = heart.remaining;
        if time <= 0. {
            self.return_king(w);
            return;
        }
        if last.floor() != time.floor() || time < 8. && time.fract() < 0.5 && last.fract() >= 0.5 {
            self.cue(Sound::Pulse);
            self.burst(heart_pos(w), vec3(3.47, 0.051, 0.023), 13, 0.113, 4.82);
        }
    }
    pub(super) fn strike_heart(&mut self, w: &World, damage: f32) {
        let Some(heart) = &mut self.run.heart else { return };
        heart.hp -= damage;
        let shattered = heart.hp <= 0.;
        self.hit = 0.22;
        self.headshot = true;
        self.fatal = shattered;
        self.burst(heart_pos(w), vec3(4.7, 0.136, 0.051), 28, 0.172, 7.);
        self.cue(Sound::Head);
        if !shattered {
            return;
        }
        self.run.heart = None;
        self.run.stats.slain += 1;
        let (xp, scrap) = self
            .actors
            .iter()
            .find(|a| a.kind == Kind::Santa)
            .map_or_else(|| Kind::Santa.reward(), Actor::reward);
        self.run.scrap += scrap;
        self.xp(xp);
        self.liberate(CITADEL);
    }
}

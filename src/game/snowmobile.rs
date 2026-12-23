//! The fortress and each town have their own machine. A bike left near a
//! trailhead stays there until the player returns to its home settlement.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Snowmobile {
    #[default]
    InTown,
    Riding,
    Parked {
        pos: Vec3,
        yaw: f32,
    },
}

impl Run {
    /// A capsule around the hull leaves room to walk beside the runners.
    /// You can still jump over the seat or turn around against a wall.
    pub(super) fn avoid_machines(&self, w: &World, mut p: Vec2, feet: f32, radius: f32) -> Vec2 {
        for (_, pos, yaw) in self.parked_machines(w) {
            let delta = p - pos.flat();
            if delta.length_squared() > 9. || feet > pos.y + 1.03 || feet + 1.82 < pos.y {
                continue;
            }
            let axis = heading(yaw);
            let normal = delta - axis * delta.dot(axis).clamp(-1.01, 1.17);
            let reach = radius + 0.51;
            if normal.length_squared() < reach * reach {
                p += normal.normalize_or(axis.perp()) * reach - normal;
            }
        }
        p
    }
    pub fn driving(&self) -> Option<usize> {
        self.snowmobiles.iter().position(|s| *s == Snowmobile::Riding)
    }

    pub fn machine_position(&self, w: &World, site: usize) -> Option<Vec2> {
        self.parked_machines(w).find(|&(id, _, _)| w.motor_pools[id].site == site).map(|(_, pos, _)| pos.flat())
    }

    pub fn parked_machines<'a>(&'a self, w: &'a World) -> impl Iterator<Item = (usize, Vec3, f32)> + 'a {
        self.snowmobiles.iter().enumerate().filter_map(|(id, &state)| match state {
            Snowmobile::InTown => {
                let home = w.motor_pools[id];
                Some((id, home.pos, home.yaw))
            }
            Snowmobile::Parked { pos, yaw } => Some((id, pos, yaw)),
            Snowmobile::Riding => None,
        })
    }

    pub(super) fn valid_machines(&self, w: &World) -> bool {
        let mut riding = 0;
        for machine in self.snowmobiles {
            match machine {
                Snowmobile::InTown => {}
                Snowmobile::Riding => {
                    riding += 1;
                    if riding > 1 || w.dungeon_at(self.pos).is_some() {
                        return false;
                    }
                }
                Snowmobile::Parked { pos, yaw } => {
                    if !pos.is_finite()
                        || !yaw.is_finite()
                        || pos.flat().abs().max_element() > LIMIT
                        || (pos.y - w.floor(pos.flat(), pos.y, 0.74)).abs() > 0.5
                        || w.dungeon_at(pos).is_some()
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub(super) fn return_machine(&mut self, w: &World, site: usize) {
        let Some(id) = w.motor_pools.iter().position(|m| m.site == site) else { return };
        if let Snowmobile::Parked { pos, .. } = self.snowmobiles[id]
            && pos.distance_squared(self.pos) > 120. * 120.
        {
            self.snowmobiles[id] = Snowmobile::InTown;
            if matches!(self.waypoint, Some(Waypoint::Snowmobile(i, _)) if site == i) {
                self.waypoint = Some(Waypoint::Snowmobile(site, w.motor_pools[id].pos.flat()));
            }
        }
    }
}

impl Game {
    pub(super) fn drive_machine(&mut self, w: &World, id: usize) {
        let vehicle = self.run.parked_machines(w).find(|p| p.0 == id);
        let Some((_, pos, yaw)) = vehicle else { return };
        if self.motion.air || self.motion.mounted || w.dungeon_at(self.run.pos).is_some() {
            return;
        }
        self.run.snowmobiles[id] = Snowmobile::Riding;
        if matches!(self.run.waypoint, Some(Waypoint::Snowmobile(site, _)) if w.motor_pools[id].site == site) {
            self.run.waypoint = None;
        }
        self.run.pos = pos;
        self.run.yaw = yaw;
        self.run.pitch = -0.062;
        self.motion.mounted = true;
        self.motion.velocity = Vec3::ZERO;
        self.motion.slide = 0.;
        self.hands = Hands::default();
        self.prompt = None;
        self.cue(Sound::Click);
        self.message("Snowmobile    /    {look} to steer    /    {crouch} to brake    /    {use} to leave");
        self.save_due = true;
    }

    pub(super) fn park(&mut self, pos: Vec3, yaw: f32) {
        if let Some(id) = self.run.driving() {
            self.run.snowmobiles[id] = Snowmobile::Parked { pos, yaw };
            self.save_due = true;
        } else {
            self.motion.parked = Some((pos, yaw));
        }
        self.motion.mounted = false;
    }
}

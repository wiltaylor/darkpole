//! A rescue is credited as soon as the chains fall. The route is just for
//! the returning elf. A reload or fast travel lets them finish it offscreen.
use super::*;

pub struct Survivor {
    pub id: usize,
    pub pos: Vec3,
    pub yaw: f32,
    pub stride: f32,
    pub pace: f32,
    path: Vec<Vec2>,
    pause: f32,
}

impl Game {
    pub fn returned(&self, w: &World, n: usize) -> Option<usize> {
        if !self.run.free[town_site(n)] {
            return None;
        }
        let id = n * JOBS + STORIES[n].jobs.iter().position(|j| j.kind == Errand::Rescue)?;
        (self.run.job_done(w, id) && !self.escaping.iter().any(|elf| elf.id == id)).then_some(id)
    }

    pub(super) fn release(&mut self, w: &World, id: usize, pos: Vec3) {
        let loc = job(id).location;
        let home = w.shelters[id / JOBS].flat();
        let door = if loc.underground() { loc.at(0., -6.) } else { pos.flat() };
        let mut path = ai::route_home(w, door, home);
        debug_assert!(
            path.first().is_some_and(|p| p.distance(home) < 3.),
            "{} stopped at {:?} near {home:?}",
            job(id).target,
            path.first()
        );
        path.insert(0, home);
        if loc.underground() {
            path.extend(loc.route(pos.flat(), door).into_iter().skip(1).rev());
        }
        self.escaping.push(Survivor {
            pos,
            id,
            yaw: bearing(self.run.pos.flat() - pos.flat()),
            stride: 0.,
            pace: 0.,
            pause: 0.72,
            path,
        });
        self.say(job(id).target, "I know the way home. I'll see you by the bell.");
    }

    pub(super) fn escape_turn(&mut self, w: &World, dt: f32) {
        self.escaping.retain_mut(|elf| {
            if elf.pause > 0. {
                elf.pause -= dt;
                return true;
            }
            let p = elf.pos.flat();
            while elf.path.last().is_some_and(|q| q.distance_squared(p) < 0.0001) {
                elf.path.pop();
            }
            let Some(&next) = elf.path.last() else { return false };
            let offset = next - p;
            elf.yaw += wrap(bearing(offset) - elf.yaw) * (dt * 11.).min(1.);
            elf.pace = (elf.pace + dt * 2.7).min(1.);
            let step = offset.clamp_length_max(5.32 * elf.pace * dt);
            elf.stride += step.length() * 3.08;
            elf.pos = w.ground(p + step);
            true
        });
    }
}

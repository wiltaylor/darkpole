//! Geography sets the opposition. Saving, walking back across a border
//! or learning a skill cannot reroll a garrison or inflate its health.
use super::*;
use Biome::*;

pub const DANGEROUS_GAP: u32 = 6;
// The first veteran district picks up at the level of the normal Crown.
pub const VETERAN_LEVELS: u32 = 54;
pub const SPORE_DELAY: f32 = 1.24;
pub const SPORE_INTERVAL: f32 = 0.88;

impl Site {
    pub fn challenge(self, veteran: bool) -> u32 {
        Biome::at(self.pos).danger(veteran) + if self.kind == SiteKind::Keep { 2 } else { 0 }
    }
}

pub struct Foe {
    pub name: &'static str,
    pub counter: &'static str,
    pub hp: f32,
    pub height: f32,
    pub speed: f32,
    pub reach: f32,
    pub windup: f32,
    pub recovery: f32,
}

impl Biome {
    pub fn foe(self) -> Foe {
        let (name, counter, hp, height, speed, reach, windup, recovery) = match self {
            Lanternwood => (
                "Lamp hunter",
                "Three hot bolts spread out like a fan. Dodge sideways or fight behind a tree.",
                90.,
                1.74,
                3.55,
                44.,
                0.68,
                2.32,
            ),
            Bloodthorn => (
                "Thorn hart",
                "Antlers drop before a straight rush. Step aside and shoot while it turns.",
                139.,
                1.97,
                5.04,
                26.,
                0.79,
                2.91,
            ),
            Whitebark => (
                "Birch wraith",
                "Blinks sideways after casting a frost dart. Tag it to follow the blue wake.",
                101.,
                1.94,
                3.81,
                46.,
                0.62,
                2.65,
            ),
            Glassfall => (
                "Prism eye",
                "Its blue sight freezes on your position. Move off the line before the rifle cracks.",
                85.,
                1.76,
                3.21,
                95.,
                1.24,
                2.96,
            ),
            Leviathan => (
                "Keelhook",
                "Throws a barbed harpoon that drags you out of cover. Break sight or sidestep.",
                171.,
                2.09,
                3.55,
                35.,
                0.84,
                2.73,
            ),
            Drowned => (
                "Drowned widow",
                "Freezes two patches of ground in succession. Leave the rings before they close.",
                116.,
                1.89,
                3.19,
                39.,
                0.71,
                3.16,
            ),
            Basalt => (
                "Slag giant",
                "The hammer sends a trail of eruptions along the ground. Run across the line.",
                212.,
                2.25,
                3.26,
                23.,
                0.91,
                3.01,
            ),
            Foundry => (
                "Mill gunner",
                "Fires a sweeping burst from its rotary gun. Wait out the burst behind cover.",
                159.,
                2.01,
                3.11,
                54.,
                0.84,
                2.45,
            ),
            Bloom => (
                "Spore host",
                "Casts a pulsing cloud and vents its last spores on death. Keep your distance.",
                103.,
                1.87,
                3.47,
                36.,
                0.83,
                3.81,
            ),
            Choir => (
                "Hush bell",
                "A toll drains stamina on contact. Duck behind a standing stone or dodge the pulse.",
                112.,
                1.88,
                3.52,
                49.,
                0.76,
                2.56,
            ),
            Rookery => (
                "Rook knight",
                "Throws a storm of spinning blades, then closes in. Use solid cover and watch the rush.",
                154.,
                2.06,
                4.17,
                43.,
                0.72,
                2.26,
            ),
            Marrow => (
                "Bone leech",
                "Drinks life through an unbroken gaze. Break sight while its censer glows.",
                129.,
                1.98,
                3.67,
                24.,
                1.18,
                2.48,
            ),
            Crown => (
                "King's herald",
                "Alternates a fan of ice lances and exploding fireballs. Keep moving between volleys.",
                188.,
                2.17,
                3.93,
                58.,
                0.84,
                2.16,
            ),
        };
        Foe { name, counter, hp, height, speed, reach, windup, recovery }
    }
    pub fn danger(self, veteran: bool) -> u32 {
        self.level() + if veteran { VETERAN_LEVELS } else { 0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Rank {
    #[default]
    Common,
    Veteran,
    Elite,
    Captain,
    Boss,
}
impl Rank {
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Veteran => "Veteran",
            Self::Elite => "Elite",
            Self::Captain => "Captain",
            Self::Boss => "Boss",
        }
    }
    fn modifier(self) -> f32 {
        match self {
            Self::Common | Self::Boss => 1.,
            Self::Veteran => 1.15,
            Self::Elite => 1.31,
            Self::Captain => 1.41,
        }
    }
}

impl Actor {
    pub(super) fn enlist(&mut self, veteran: bool) {
        use Kind::*;
        if self.kind.passive() || self.quarry().is_some() {
            return;
        }
        let b = match (self.kind, self.group) {
            // Road patrols fan out either side of a border, but the
            // level reported for their specialist stays consistent.
            (Revenant(b), _) => b,
            (_, Group::Detail(id, _)) => BIOMES[id / JOBS],
            (_, Group::Guard(site) | Group::Reserve(site) | Group::Summoned(site)) => {
                Biome::at(SITES[site].pos)
            }
            _ => Biome::at(self.home),
        };
        self.rank = match (self.kind, self.group) {
            (k, _) if k.boss() => Rank::Boss,
            (_, Group::Detail(_, 0)) => Rank::Captain,
            (Revenant(_), _) => Rank::Elite,
            (Rimeguard | Powderman | Cantor | Sawyer, _) if b.level() > 10 || veteran => Rank::Elite,
            (Rimeguard | Powderman | Cantor | Sawyer | Brute | Hexer, _)
            | (_, Group::Reserve(_) | Group::Escort(..)) => Rank::Veteran,
            (Musketeer, Group::Guard(i)) if i > 1 => Rank::Veteran,
            _ => Rank::Common,
        };
        self.level = b.danger(veteran)
            + match self.rank {
                Rank::Common => 0,
                Rank::Veteran => 1,
                Rank::Elite if b == Lanternwood => 1,
                Rank::Elite => 2,
                Rank::Captain => 3,
                Rank::Boss if self.kind == Santa => 0,
                Rank::Boss => 2,
            };
        self.hp = self.max_hp();
    }

    pub(super) fn toughness(&self) -> f32 {
        if matches!(self.group, Group::Ambush(_)) {
            return 0.68;
        }
        // Armour increasingly outpaces a field gun's linear +4.6% chassis.
        // Cap the increasing slope to keep the second campaign playable.
        let n = self.steps();
        let rate = if self.kind.boss() {
            0.040 + 0.00060 * n.min(60.)
        } else if self.kind.wild() {
            0.011
        } else {
            0.055 + 0.00088 * n.min(60.)
        };
        (1. + n * rate) * self.rank.modifier()
    }
    fn steps(&self) -> f32 {
        self.level.saturating_sub(1) as f32
    }
    pub fn force(&self) -> f32 {
        if matches!(self.group, Group::Ambush(_)) {
            return 0.52;
        }
        let n = self.steps();
        let rate = if self.kind.wild() { 0.014 } else { 0.034 + 0.00048 * n.min(60.) };
        (1. + n * rate) * self.rank.modifier().sqrt()
    }
    pub fn reward(&self) -> (u32, u32) {
        let (xp, scrap) = self.kind.reward();
        let n = self.level.saturating_sub(1);
        let extra = match self.rank {
            Rank::Common => 0,
            Rank::Veteran => 4,
            Rank::Elite => 12,
            Rank::Captain => 45,
            Rank::Boss => 80,
        };
        (xp + n / 3 + extra, scrap + n / 9 + extra / 5)
    }
    pub fn charge_attack(&self) -> bool {
        match self.kind {
            Kind::Huntsman | Kind::Revenant(Bloodthorn) => true,
            Kind::Revenant(Rookery) => self.attack_count % 2 == 1,
            _ => false,
        }
    }
}

impl Game {
    pub(super) fn revenant_attack(&mut self, w: &World, id: usize, b: Biome, start: Vec3, body: Vec3) {
        let a = &self.actors[id];
        let aim = a.aim;
        let scale = a.force();
        let spot = a.pos;
        let saved = a.sightline;
        let forward = (aim - start.flat()).normalize_or_zero();
        let shot = a.attack_count;
        let ally = a.ally_target;
        let burst = a.burst_left;
        // The gunner's individual reports and the crack of the sniper
        // replace the rush of air on the other projectiles.
        match b {
            Glassfall => self.sound(Sound::Shot(Style::Frost), start),
            Foundry => (),
            _ => self.sound(Sound::Arrow, start),
        }
        match b {
            Basalt => {
                // Telegraph a line that runs toward and past the last
                // spotted position, ending early against solid cover.
                let d = aim.distance(start.flat());
                for i in 0..4 {
                    let q = start.flat() + forward * (d - 6. + i as f32 * 3.).max(1.);
                    if !w.visible(start, w.ground(q) + Vec3::Y) {
                        break;
                    }
                    self.warning(w, q, 2.61, 0.62 + i as f32 * 0.18, 26. * scale, false);
                }
                self.sound(Sound::Land, start);
                return;
            }
            Drowned => {
                self.warning(w, aim, 3.41, 1.17, 24. * scale, true);
                self.warning(w, aim + forward * 4.8, 3.22, 1.68, 22. * scale, true);
                return;
            }
            Bloom => {
                self.spores(w, aim, scale, 3);
                return;
            }
            Marrow => {
                // A fresh visibility test lets the player dodge after the
                // leech has begun winding up, including behind a tomb wall.
                if body.distance(start) < 26. && w.visible(start, body) {
                    let amount = 16. * scale;
                    let drained = if let Some(ally) = ally {
                        self.hurt_ally(ally, amount)
                    } else {
                        let before = self.run.hp.max(0.);
                        self.damage(amount, start, b.foe().name);
                        before - self.run.hp.max(0.)
                    };
                    let a = &mut self.actors[id];
                    a.hp = (a.hp + drained * 1.6).min(a.max_hp());
                    self.traces.push(Trace { a: body, b: start, color: vec3(2.8, 0.12, 0.54), life: 0.39 });
                    self.burst(start, vec3(2.3, 0.067, 0.29), 21, 0.123, 3.91);
                }
                return;
            }
            _ => (),
        }
        let (kind, speed, damage, count, radius, spread) = match b {
            Lanternwood => (Missile::Ember, 19., 8., 3, 0.09, 0.24),
            Whitebark => (Missile::Ice, 24., 12., 1, 0.15, 0.),
            Glassfall => (Missile::Ice, 112., 25., 1, 0.06, 0.),
            Leviathan => (Missile::Harpoon, 28., 15., 1, 0.12, 0.),
            Foundry => (Missile::Round, 55., 7., 1, 0.052, 0.),
            Choir => (Missile::Chime, 25., 15., 1, 0.21, 0.),
            Rookery => (Missile::Saw, 21., 10., 5, 0.17, 0.15),
            Crown if shot % 2 == 1 => (Missile::Ice, 31., 13., 5, 0.12, 0.13),
            Crown => (Missile::Ember, 26., 26., 3, 2.63, 0.31),
            _ => return,
        };
        let target = match b {
            Glassfall => saved,
            Foundry => {
                // Use the existing windup clock between rounds so getting
                // staggered or killed interrupts the rest of the salvo.
                let remaining = if burst == 0 { 4 } else { burst - 1 };
                self.actors[id].burst_left = remaining;
                if remaining > 0 {
                    self.actors[id].windup = 0.116;
                }
                self.sound(Sound::Shot(Style::Heavy), start);
                saved + forward.perp().at(0.) * (remaining as f32 - 2.) * 0.72
            }
            _ => body,
        };
        let dir = (target - start).normalize_or_zero();
        for j in 0..count {
            let offset = j as f32 - (count - 1) as f32 * 0.5;
            let velocity = glam::Quat::from_rotation_y(offset * spread) * dir * speed;
            self.projectiles.push(Projectile {
                kind,
                pos: start,
                velocity,
                life: 4.8,
                damage: damage * scale,
                radius,
            });
        }
        if b == Whitebark {
            let side = forward.perp() * if shot % 2 == 1 { 1. } else { -1. };
            for distance in [6.61, -5.92, 3.54, -3.37] {
                let p = spot.flat() + side * distance;
                let q = w.ground(p);
                if p.abs().max_element() > LIMIT
                    || !w.clear(p, 0.68)
                    || !w.visible(start, q + Vec3::Y * 1.21)
                    || w.dungeon_at(q) != w.dungeon_at(spot)
                    || p.distance(self.actors[id].home) > 64.
                {
                    continue;
                }
                self.actors[id].pos = q;
                self.actors[id].route.clear();
                self.burst(start, vec3(0.18, 1.19, 2.11), 19, 0.23, 4.);
                self.burst(q + Vec3::Y, vec3(0.18, 1.19, 2.11), 22, 0.156, 3.6);
                self.traces.push(Trace { a: start, b: q + Vec3::Y, color: vec3(0.18, 0.98, 1.69), life: 0.22 });
                break;
            }
        }
    }
    pub(super) fn spores(&mut self, w: &World, p: Vec2, force: f32, count: u32) {
        for i in 0..count {
            let time = SPORE_DELAY + SPORE_INTERVAL * i as f32;
            self.hazards.push(Hazard {
                pos: w.ground(p),
                radius: 4.11,
                remaining: time,
                duration: time,
                damage: 9. * force,
                element: Element::Spores,
            });
        }
    }
    pub(super) fn spore_pulse(&mut self, w: &World, h: &Hazard) {
        let center = h.pos + Vec3::Y * 0.91;
        self.burst(center, vec3(0.59, 0.94, 0.084), 35, 0.47, 5.42);
        self.sound(Sound::Pulse, center);
        if self.run.pos.distance(h.pos) < h.radius && w.visible(center, self.eye()) {
            self.damage(h.damage, center, "Sulphur spores");
        }
        let allies: Vec<_> = self.allies().collect();
        for (target, pos) in allies {
            if pos.distance(h.pos) < h.radius && w.visible(center, pos + Vec3::Y) {
                self.hurt_ally(target, h.damage);
            }
        }
    }
}

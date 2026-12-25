use super::{Rank, Run};
use crate::{math::*, world::*};
use glam::{Vec2, Vec3, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Revenant(Biome),
    Thrall,
    Musketeer,
    Hexer,
    Brute,
    Hound,
    Sawyer,
    Rimeguard,
    Powderman,
    Cantor,
    Huntsman,
    Matron,
    Founder,
    Bishop,
    Santa,
    Stag,
    Hare,
    Wolf,
    Bear,
}
use Kind::*;
impl Kind {
    pub fn boss(self) -> bool {
        matches!(self, Huntsman | Matron | Founder | Bishop | Santa)
    }
    pub fn wild(self) -> bool {
        matches!(self, Stag | Hare | Wolf | Bear)
    }
    pub fn passive(self) -> bool {
        matches!(self, Stag | Hare)
    }
    pub fn ranged(self) -> bool {
        matches!(self, Revenant(_) | Hexer | Musketeer | Matron | Founder | Bishop | Santa | Cantor | Sawyer)
    }
    pub fn name(self) -> &'static str {
        match self {
            Revenant(b) => b.foe().name,
            Thrall => "Hollow elf",
            Musketeer => "Deadeye",
            Hexer => "Hex weaver",
            Brute => "Ironbound",
            Hound => "Grave hound",
            Sawyer => "Sawyer",
            Rimeguard => "Rimeguard",
            Powderman => "Powder bearer",
            Cantor => "Cantor",
            Huntsman => WARDENS[0],
            Matron => WARDENS[1],
            Founder => WARDENS[2],
            Bishop => WARDENS[3],
            Santa => SANTA,
            Stag => "Reindeer",
            Hare => "Snow hare",
            Wolf => "Timber wolf",
            Bear => "Polar bear",
        }
    }
    pub fn hp(self) -> f32 {
        match self {
            Revenant(b) => b.foe().hp,
            Thrall => 84.,
            Musketeer => 75.,
            Hexer => 112.,
            Brute => 245.,
            Hound => 59.,
            Sawyer => 121.,
            Rimeguard => 156.,
            Powderman => 92.,
            Cantor => 122.,
            Huntsman => 1590.,
            Matron => 1710.,
            Founder => 2090.,
            Bishop => 2260.,
            Santa => 4080.,
            Stag => 86.,
            Hare => 16.,
            Wolf => 69.,
            Bear => 240.,
        }
    }
    pub fn height(self) -> f32 {
        match self {
            Revenant(b) => b.foe().height,
            Thrall | Musketeer => 1.63,
            Hexer => 1.82,
            Brute => 2.19,
            Hound | Wolf => 0.94,
            Sawyer => 1.82,
            Rimeguard => 2.14,
            Powderman => 1.77,
            Cantor => 1.93,
            Huntsman => 3.51,
            Matron => 3.28,
            Founder => 3.66,
            Bishop => 3.32,
            Santa => 4.23,
            Stag => 1.89,
            Hare => 0.51,
            Bear => 1.64,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Revenant(b) => b.foe().speed,
            Thrall => 4.15,
            Musketeer => 3.6,
            Hexer => 3.47,
            Brute => 3.32,
            Hound => 7.71,
            Sawyer => 3.94,
            Rimeguard => 3.34,
            Powderman => 5.65,
            Cantor => 3.37,
            Huntsman => 6.8,
            Matron => 4.65,
            Founder => 3.5,
            Bishop => 4.4,
            Santa => 5.38,
            Stag => 9.95,
            Hare => 6.41,
            Wolf => 7.7,
            Bear => 5.8,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Hare => 0.22,
            Stag => 0.54,
            Wolf | Hound => 0.43,
            Bear => 0.75,
            _ => self.height() * 0.204,
        }
    }
    pub fn reward(self) -> (u32, u32) {
        match self {
            Revenant(_) => (38, 12),
            Thrall | Musketeer | Hound => (21, 5),
            Hexer | Brute => (35, 10),
            Sawyer | Rimeguard | Powderman | Cantor => (41, 14),
            _ if self.wild() => (12, 0),
            _ => (225, 110),
        }
    }
    pub fn head(self, pos: Vec3, yaw: f32) -> (Vec3, f32) {
        let (height, offset, r) = match self {
            Stag => (1.61, 0.66, 0.255),
            Hare => (0.36, 0.19, 0.139),
            Wolf | Hound => (0.76, 0.52, 0.224),
            Bear => (1.17, 0.93, 0.39),
            _ => (self.height() * 0.88, self.height() * 0.042, self.height() * 0.135),
        };
        (pos + (heading(yaw) * offset).at(height), r)
    }
    /// The field model and the headshot sphere follow the same charge pose.
    pub fn dip(self, cast: f32) -> f32 {
        cast * match self {
            Stag => 0.348,
            Hare => 0.059,
            Wolf => 0.104,
            Bear => 0.177,
            _ => 0.,
        }
    }
    fn ray(self, pos: Vec3, yaw: f32, o: Vec3, dir: Vec3, dip: f32) -> Option<(f32, bool)> {
        let (p, r) = self.head(pos, yaw);
        if let Some(t) = ray_sphere(o, dir, p - Vec3::Y * dip, r) {
            return Some((t, true));
        }
        let h = self.height();
        let (a, b, rad) = match self {
            Stag => (0.87, 0.39, 0.46),
            Wolf | Hound => (0.54, 0.38, 0.34),
            Bear => (0.87, 0.54, 0.68),
            Hare => (0.21, 0.11, 0.19),
            _ => (0., 0., self.radius()),
        };
        let mut t = f32::INFINITY;
        for j in -1..=1 {
            let center = if b == 0. {
                pos + Vec3::Y * h * (0.45 + j as f32 * 0.226)
            } else {
                pos + (heading(yaw) * (b * j as f32)).at(a)
            };
            if let Some(v) = ray_sphere(o, dir, center, rad) {
                t = t.min(v);
            }
        }
        t.is_finite().then_some((t, false))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Ambush(usize),
    Guard(usize),
    Escort(usize, usize),
    Road(usize),
    Patrol,
    Detail(usize, usize),
    Wildlife,
    Quarry(usize),
    Reserve(usize),
    Summoned(usize),
}
impl Group {
    pub fn pacified(self, run: &Run) -> bool {
        match self {
            Self::Road(r) => run.free[keep(r)],
            Self::Detail(id, _) => run.free[CITADEL] && !run.active_job(id),
            Self::Patrol | Self::Escort(..) => run.free[CITADEL],
            _ => false,
        }
    }
    pub fn site(self) -> Option<usize> {
        match self {
            Self::Guard(i) | Self::Reserve(i) | Self::Summoned(i) => Some(i),
            _ => None,
        }
    }
}
pub struct Actor {
    pub kind: Kind,
    pub level: u32,
    pub rank: Rank,
    pub group: Group,
    pub hunt: Option<super::Hunt>,
    pub pos: Vec3,
    pub home: Vec2,
    pub yaw: f32,
    pub hp: f32,
    pub hal: bool,
    pub enabled: bool,
    pub looted: bool,
    pub ally_target: Option<super::AllyTarget>,
    pub death_age: f32,
    pub investigate: f32,
    pub alert: f32,
    pub notice: f32,
    pub tagged: f32,
    pub stagger: f32,
    pub cooldown: f32,
    pub windup: f32,
    pub attack_count: u32,
    pub phase: u8,
    pub charge: f32,
    pub aim: Vec2,
    pub sightline: Vec3,
    pub burst_left: u8,
    pub burn: f32,
    pub burn_tick: f32,
    pub slow: f32,
    pub stride: f32,
    pub moving: bool,
    pub speed: f32,
    pub waypoint: Vec2,
    pub dwell: f32,
    pub sense: f32,
    pub can_see: bool,
    pub last_seen: Vec2,
    pub route: Vec<Vec2>,
    pub repath: f32,
    pub flash: f32,
}
impl Actor {
    pub fn new(kind: Kind, group: Group, pos: Vec3, rng: &mut Rng) -> Self {
        let p = pos.flat();
        Actor {
            kind,
            level: 1,
            rank: Rank::Common,
            group,
            hunt: None,
            pos,
            home: p,
            yaw: rng.range(-std::f32::consts::PI, std::f32::consts::PI),
            hp: kind.hp(),
            hal: false,
            enabled: !matches!(group, Group::Reserve(_)),
            looted: false,
            ally_target: None,
            death_age: 0.,
            investigate: 0.,
            alert: 0.,
            notice: 0.,
            tagged: 0.,
            stagger: 0.,
            cooldown: rng.range(0.42, 1.28),
            windup: 0.,
            attack_count: 0,
            phase: 0,
            charge: 0.,
            aim: p,
            sightline: pos,
            burst_left: 0,
            burn: 0.,
            burn_tick: 0.,
            slow: 0.,
            stride: rng.range(0., 6.),
            moving: false,
            speed: 0.,
            waypoint: p,
            dwell: rng.range(0., 4.),
            sense: rng.range(0., 0.29),
            can_see: false,
            last_seen: p,
            route: vec![],
            repath: 0.,
            flash: 0.,
        }
    }
    pub fn name(&self) -> &'static str {
        if let Some(r) = self.quarry() {
            super::LEGENDS[r].name
        } else if self.hal {
            "Hal, mill hand"
        } else if let Group::Detail(id, 0) = self.group {
            job(id).target
        } else {
            self.kind.name()
        }
    }
    pub fn quarry(&self) -> Option<usize> {
        if let Group::Quarry(i) = self.group { Some(i) } else { None }
    }
    pub fn max_hp(&self) -> f32 {
        let base = if matches!(self.group, Group::Detail(_, 0)) {
            285. + self.kind.hp()
        } else {
            self.quarry().map_or_else(|| self.kind.hp(), |r| super::LEGENDS[r].hp)
        };
        base * self.toughness()
    }
    pub fn scale(&self) -> f32 {
        self.quarry().map_or(1., |r| super::LEGENDS[r].scale)
    }
    pub fn radius(&self) -> f32 {
        self.kind.radius() * self.scale()
    }
    pub fn height(&self) -> f32 {
        self.kind.height() * self.scale()
    }
    pub fn cast(&self) -> f32 {
        if self.charge > 0. && (self.quarry().is_some() || matches!(self.kind, Revenant(_))) {
            1.
        } else if self.windup > 0. {
            if let Revenant(b) = self.kind {
                (1. - self.windup / b.foe().windup).clamp(0., 1.)
            } else {
                (1. - self.windup) * 1.16
            }
        } else {
            0.
        }
    }
    fn dip(&self) -> f32 {
        if self.quarry().is_some() { self.kind.dip(self.cast()) } else { 0. }
    }
    pub fn ray(&self, o: Vec3, dir: Vec3) -> Option<(f32, bool)> {
        if self.quarry().is_none() {
            return self.kind.ray(self.pos, self.yaw, o, dir, 0.);
        }
        let scale = self.scale();
        self.kind
            .ray(Vec3::ZERO, self.yaw, (o - self.pos) / scale, dir, self.dip())
            .map(|(t, head)| (t * scale, head))
    }
    /// A gun bundles its owner's salvage on death. Let the soldier finish
    /// falling even though the normal loot action is already taken.
    pub fn present(&self) -> bool {
        self.enabled
            && (self.hp > 0.
                || if self.looted {
                    self.death_age < 7. && !self.kind.wild() && !self.kind.boss()
                } else {
                    self.death_age <= 190.
                })
    }
    pub fn alive(&self) -> bool {
        self.enabled && self.hp > 0.
    }
    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * self.height() * 0.59
    }
    pub fn head(&self) -> Vec3 {
        self.pos + (self.kind.head(Vec3::ZERO, self.yaw).0 - Vec3::Y * self.dip()) * self.scale()
    }
    pub fn attack_origin(&self) -> Vec3 {
        self.head() - Vec3::Y * (0.14 * self.kind.height())
    }
    pub fn aware(&self) -> bool {
        self.alert > 0.
    }
    pub fn wake(&mut self, p: Vec2) {
        self.end_hunt();
        self.investigate = 0.;
        self.last_seen = p;
        self.notice = 1.;
        self.alert = if self.kind.passive() { 6. } else { 13. };
    }
}
pub const SPECIALISTS: [Kind; 4] = [Sawyer, Rimeguard, Powderman, Cantor];
pub fn populate(world: &World, run: &Run) -> Vec<Actor> {
    let mut result = Vec::with_capacity(2200);
    let mut rng = Rng::new(0x1abe1);
    let mut spawn = |kind: Kind, group: Group, p: Vec2, rand: &mut Rng| {
        let mut q = world.safe_pos(p, kind.radius() + 0.27);
        if group == Group::Wildlife
            && let Some(id) = world.dungeon_at(world.ground(q))
        {
            q = world.safe_pos(job(id).location.at(19., -14.), kind.radius() + 0.27);
        }
        let mut a = Actor::new(kind, group, world.ground(q), rand);
        a.enlist(run.veteran);
        if let Some(i) = group.site() {
            if run.free[i] || run.dead.contains(&result.len()) || kind == Santa && run.heart.is_some() {
                a.hp = 0.;
                a.looted = true;
                a.enabled = false;
            } else if matches!(group, Group::Reserve(_)) {
                a.enabled = world.alarm(i).is_some_and(|(id, _)| run.raised.contains(&id));
            }
        }
        if group.pacified(run) {
            a.enabled = false;
        }
        result.push(a);
    };
    for (i, s) in SITES.iter().enumerate().skip(1) {
        let town = s.kind == SiteKind::Town;
        let n = if town {
            if i == 1 { 6 } else { 7 + i % 4 }
        } else if i == CITADEL {
            8
        } else {
            4
        };
        if !town {
            let boss = if i == CITADEL { Santa } else { [Huntsman, Matron, Founder, Bishop][s.region] };
            spawn(boss, Group::Guard(i), s.pos + vec2(0., -4.), &mut rng);
        }
        let start = rng.unit() * std::f32::consts::TAU;
        for j in 0..n {
            let a = start + j as f32 / n as f32 * std::f32::consts::TAU;
            let r = match j % 4 {
                0 => 10.,
                1 => 31.,
                2 => 40.,
                _ => 18.,
            };
            let k = if (town && j == 5) || (!town && j == 0) {
                Revenant(Biome::at(s.pos))
            } else if i == 1 {
                [Thrall, Musketeer, Thrall, Hound, Thrall, Musketeer][j]
            } else if i == CITADEL && j % 2 == 1 {
                SPECIALISTS[j / 2]
            } else if i != CITADEL && j == if town { 4 } else { 2 } {
                SPECIALISTS[s.region]
            } else {
                [Thrall, Musketeer, Hound, Brute, Hexer, Musketeer, Thrall, Hexer, Brute, Hound][j]
            };
            spawn(k, Group::Guard(i), s.pos + heading(a) * r, &mut rng);
        }
        if run.veteran {
            // Two extra sentries at every bell, including the four keeps.
            for j in 0..2 {
                let k = SPECIALISTS[(s.region + 1 + j) % 4];
                spawn(k, Group::Guard(i), s.pos + heading(start + 0.49 + j as f32 * 2.8) * 27., &mut rng);
            }
        }
        if town {
            for k in [Thrall, Hound, Musketeer] {
                spawn(k, Group::Reserve(i), s.pos + rng.dir() * 47., &mut rng);
            }
        }
    }
    for (i, p) in world.posts.iter().enumerate() {
        let heavy = if rng.unit() < 0.43 { Brute } else { Hound };
        let watch = if i % 2 == 0 { Revenant(Biome::at(*p)) } else { Musketeer };
        for k in [Thrall, watch, if i % 3 == 0 { SPECIALISTS[region(*p)] } else { heavy }] {
            spawn(k, Group::Patrol, *p + rng.offset(8.), &mut rng)
        }
    }
    for road in &world.terrain.roads {
        for (leg, &p) in road.iter().skip(8).step_by(15).enumerate() {
            if SITES.iter().any(|s| s.pos.distance(p) < 147.) {
                continue;
            }
            let watch = if leg % 3 == 1 { Revenant(Biome::at(p)) } else { Thrall };
            for k in [watch, if rng.unit() < 0.66 { Musketeer } else { Hexer }] {
                spawn(k, Group::Road(region(p)), p + rng.offset(9.), &mut rng);
            }
        }
    }
    for p in [vec2(-58., 2048.), vec2(89., 2105.)] {
        spawn(Stag, Group::Wildlife, p, &mut rng);
    }
    for j in 0..1150 {
        let p = if j < 400 {
            let road = &world.terrain.roads[rng.index(world.terrain.roads.len())];
            road[rng.index(road.len())] + rng.dir() * rng.range(22., 90.)
        } else {
            vec2(rng.range(-3100., 3100.), rng.range(-3100., 3100.))
        };
        if SITES.iter().any(|s| s.pos.distance(p) < 106.) || p.abs().max_element() > LIMIT {
            continue;
        }
        let k = match rng.index(18) {
            0 => Bear,
            1..=3 => Wolf,
            4..=7 => Hare,
            _ => Stag,
        };
        spawn(k, Group::Wildlife, p, &mut rng);
        if rng.unit() < 0.31 && k != Bear {
            spawn(k, Group::Wildlife, p + rng.offset(11.), &mut rng);
        }
    }
    if let Some(hal) = result.iter_mut().find(|a| a.group == Group::Guard(1) && a.kind == Thrall) {
        hal.hal = true;
    }
    // Keep local losses independent of the campaign's garrison identifiers.
    for id in 0..LOCATIONS {
        let j = job(id);
        let loc = j.location;
        let n = id / JOBS;
        let region = n / 3;
        for member in 0..=SENTRIES {
            let (kind, p) = match member {
                0 if j.kind != Errand::Slay => continue,
                0 => (SPECIALISTS[region], loc.objective(0, j.kind)),
                _ => {
                    let group = [
                        Thrall,
                        Revenant(BIOMES[n]),
                        if id % 2 == 0 { Hound } else { Hexer },
                        if id == 0 {
                            Thrall
                        } else if run.veteran {
                            Brute
                        } else {
                            SPECIALISTS[region]
                        },
                    ];
                    (group[member - 1], loc.sentry(member - 1))
                }
            };
            if run.quests[n].slain[id % JOBS] & (1 << member) != 0 {
                continue;
            }
            let mut a = Actor::new(kind, Group::Detail(id, member), world.ground(p), &mut rng);
            a.enlist(run.veteran);
            a.enabled = !a.group.pacified(run);
            a.yaw = loc.yaw();
            result.push(a);
        }
    }
    run.add_raiders(world, &mut result, &mut rng);
    result
}

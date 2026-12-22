use super::*;
const BASE: Vec2 = Vec2::new(415., 154.);
const SIZE: f32 = 658.;
const MID: Vec2 = Vec2::new(744., 483.);

#[derive(Clone, Copy)]
enum Target {
    Lookout(usize),
    Tithe(usize, Vec2),
    Site(usize),
    Camp(usize),
    Pin(Vec2),
    Prison(usize),
    Hunt(usize, Vec2),
}
impl Target {
    fn point(self, w: &World) -> Vec2 {
        match self {
            Self::Lookout(i) => w.points[i].pos.flat(),
            Self::Site(i) => SITES[i].pos,
            Self::Camp(i) => w.camps[i],
            Self::Pin(p) | Self::Tithe(_, p) | Self::Hunt(_, p) => p,
            Self::Prison(i) => w.points[w.prisons[i]].pos.flat(),
        }
    }
    fn waypoint(self, w: &World) -> Waypoint {
        match self {
            Self::Hunt(r, p) => Waypoint::Hunt(r, p),
            Self::Tithe(r, _) => Waypoint::Tithe(r),
            Self::Site(i) => Waypoint::Site(i),
            Self::Prison(i) => Waypoint::Rescue(i, self.point(w)),
            _ => Waypoint::Pin(self.point(w)),
        }
    }
}
pub struct Atlas {
    center: Vec2,
    zoom: f32,
    selected: Target,
    hover: Option<Target>,
    drag: Option<(Vec2, Vec2, Target, Option<Waypoint>)>,
}
impl Default for Atlas {
    fn default() -> Self {
        Self { center: Vec2::ZERO, zoom: 1., selected: Target::Site(0), hover: None, drag: None }
    }
}
impl Atlas {
    pub fn enter(&mut self, g: &Game) {
        self.selected = match g.run.waypoint {
            Some(Waypoint::Hunt(r, p)) => Target::Hunt(r, p),
            Some(Waypoint::Tithe(r)) => Target::Tithe(r, g.run.tithes[r].pos.flat()),
            Some(Waypoint::Rescue(i, _)) => Target::Prison(i),
            Some(Waypoint::Site(i) | Waypoint::Shop(i, _)) => Target::Site(i),
            Some(Waypoint::Pin(p)) => Target::Pin(p),
            None => Target::Site(g.run.objective()),
        };
        self.hover = None;
        self.drag = None;
    }
    fn scale(&self) -> f32 {
        SIZE * self.zoom / (2. * LIMIT)
    }
    fn clamp(&mut self) {
        let bound = Vec2::splat(LIMIT * (1. - 1. / self.zoom));
        self.center = self.center.clamp(-bound, bound);
    }
    fn project(&self, p: Vec2) -> Option<Vec2> {
        let q = (p - self.center) * self.scale();
        (q.abs().max_element() < SIZE * 0.5 - 2.).then_some(q + MID)
    }
    fn world(&self, q: Vec2) -> Vec2 {
        self.center + (q - MID) / self.scale()
    }
    fn identify(&self, p: Vec2, g: &Game, w: &World) -> Target {
        let mut best = 16.;
        let mut selected = Target::Pin(self.world(p));
        for (i, s) in SITES.iter().enumerate() {
            if let Some(q) = self.project(s.pos)
                && q.distance(p) < best
            {
                selected = Target::Site(i);
                best = q.distance(p);
            }
        }
        for (r, s) in g.run.tithes.iter().enumerate() {
            if !s.recovered
                && let Some(q) = self.project(s.pos.flat())
                && q.distance(p) < best.min(13.)
            {
                selected = Target::Tithe(r, s.pos.flat());
                best = q.distance(p);
            }
        }
        for (r, stage) in g.run.hunts.iter().enumerate() {
            if (self.zoom > 1.3 || matches!(self.selected,Target::Hunt(i,_) if i==r))
                && let Some(pos) = stage.target(w, r)
                && let Some(q) = self.project(pos)
                && q.distance(p) < best.min(13.)
            {
                selected = Target::Hunt(r, pos);
                best = q.distance(p);
            }
        }
        if self.zoom > 1.3 {
            for (i, id) in w.prisons.iter().copied().enumerate() {
                if !g.run.used.contains(&id)
                    && let Some(q) = self.project(w.points[id].pos.flat())
                    && q.distance(p) < best.min(13.)
                {
                    selected = Target::Prison(i);
                    best = q.distance(p);
                }
            }
        }
        if self.zoom > 1.85 {
            for (i, pt) in w.points.iter().enumerate() {
                if pt.kind == PointKind::Ladder
                    && let Some(q) = self.project(pt.pos.flat())
                    && q.distance(p) < best.min(11.)
                {
                    selected = Target::Lookout(i);
                    best = q.distance(p);
                }
            }
        }
        for &id in &g.run.camps {
            if let Some(q) = self.project(w.camps[id])
                && q.distance(p) < best.min(10.)
            {
                selected = Target::Camp(id);
                best = q.distance(p);
            }
        }
        selected
    }
}
pub fn site_color(g: &Game, i: usize) -> Color {
    if g.run.free[i] {
        TEAL
    } else if !g.run.open(i) {
        0xc7b4b1ff
    } else if SITES[i].kind == SiteKind::Town {
        RED
    } else {
        0xff8a61ff
    }
}
impl Ui {
    pub(super) fn map_input(&mut self, g: &mut Game, w: &World, cmd: &Commands) -> Option<Action> {
        let p = &cmd.pointer;
        let pos = p.pos;
        let inside = (pos - MID).abs().max_element() < SIZE * 0.5;
        let a = &mut self.map;
        let plus = cmd.key(Key::Equal) || cmd.key(Key::NumpadAdd);
        let minus = cmd.key(Key::Minus) || cmd.key(Key::NumpadSubtract);
        let wheel = if inside { -p.scroll } else { 0 } + plus as i32 - minus as i32;
        if wheel != 0 {
            let pivot = if inside { pos } else { MID };
            let before = a.world(pivot);
            a.zoom = (a.zoom * 1.53f32.powi(wheel)).clamp(1., 12.);
            a.center += before - a.world(pivot);
            a.clamp();
        }
        if cmd.key(Key::KeyR) {
            a.zoom = 1.;
            a.center = Vec2::ZERO;
        }
        if cmd.key(Key::KeyC) {
            a.center = g.run.pos.flat();
            a.zoom = 5.;
            a.clamp();
        }
        if cmd.key(Key::Tab) {
            let next = if let Target::Site(i) = a.selected { (i + 1) % SITE_COUNT } else { g.run.objective() };
            a.selected = Target::Site(next);
            a.center = SITES[next].pos;
            a.clamp();
        }
        if p.click && inside {
            a.drag = Some((pos, a.center, a.selected, g.run.waypoint));
            a.selected = a.identify(pos, g, w);
            g.run.waypoint = Some(a.selected.waypoint(w));
            g.cue(Sound::Click);
        }
        if p.held {
            if let Some((origin, center, selection, waypoint)) = a.drag
                && origin.distance(pos) > 6.
            {
                a.center = center + (origin - pos) / a.scale();
                a.clamp();
                g.run.waypoint = waypoint;
                a.selected = selection;
            }
        } else {
            a.drag = None;
        }
        if cmd.key(Key::Tab) || !inside || p.held {
            a.hover = None;
        } else if p.moved || p.click || wheel != 0 {
            a.hover = Some(a.identify(pos, g, w));
        }
        if p.right && inside {
            a.selected = a.identify(pos, g, w);
            return Some(Action::Travel);
        }
        if (cmd.key(Key::KeyF) || cmd.key(Key::Enter) || cmd.key(Key::KeyE))
            && let Some(target) = a.hover.filter(|t| !matches!(t, Target::Pin(_)))
        {
            a.selected = target;
        }
        if cmd.key(Key::KeyF) {
            return Some(Action::Travel);
        }
        if cmd.key(Key::KeyG)
            && let Target::Site(i) = a.hover.unwrap_or(a.selected)
            && w.shop(i).is_some()
        {
            return Some(Action::FindShop(Some(i)));
        }
        if cmd.key(Key::Enter) || cmd.key(Key::KeyE) {
            return Some(Action::Mark);
        }
        if cmd.key(Key::Backspace) || cmd.key(Key::Delete) {
            return Some(Action::Clear);
        }
        None
    }
    pub(super) fn mark(&mut self, w: &World, g: &mut Game) {
        g.run.waypoint = Some(self.map.selected.waypoint(w));
        g.cue(Sound::Click);
        self.hint("Waypoint set");
    }
    pub(super) fn fast_travel(&mut self, w: &World, g: &mut Game) {
        if g.danger() {
            self.hint("Lose your pursuers before travelling");
            return;
        }
        let (pos, rest) = match self.map.selected {
            Target::Site(i) if g.run.free[i] => (SITES[i].pos + v(0., if i == HOME { 17. } else { 6. }), true),
            Target::Camp(i) if g.run.camps.contains(&i) => (w.camps[i] + v(0., 2.7), false),
            Target::Lookout(i) if g.run.discovered.contains(&i) => {
                g.travel(w, w.points[i].pos.flat(), false);
                g.climb(w, i);
                self.open(Play, g);
                return;
            }
            Target::Lookout(_) => {
                self.hint("Climb this lookout to open fast travel");
                return;
            }
            _ => {
                self.hint("Select a haven, camp or surveyed lookout");
                return;
            }
        };
        g.run.waypoint = None;
        g.travel(w, pos, rest);
        self.open(Play, g);
    }
    pub(super) fn atlas(&mut self, c: &mut Canvas, w: &World, g: &Game, b: &crate::controls::Bindings) {
        let a = &self.map;
        c.label(73., 179., "THE FOUR REGIONS", 18., GOLD);
        c.edge(73., 209., 294., FAINT);
        for (r, region) in REGIONS.iter().enumerate() {
            let y = 247. + r as f32 * 101.;
            let k = keep(r);
            let color = if g.run.free[k] { TEAL } else { SILVER };
            c.icon(if g.run.free[k] { Glyph::Star } else { Glyph::Skull }, v(91., y), 15., color);
            c.heading(119., y, region, 21., color);
            for i in 0..3 {
                c.rect(
                    119. + i as f32 * 54.,
                    y + 34.,
                    49.,
                    5.,
                    if g.run.free[1 + 4 * r + i] { TEAL } else { 0x41444bff },
                );
            }
            c.right(365., y + 36., &format!("{} / 3", g.run.town_count(r)), 19., color);
            c.text(
                119.,
                y + 63.,
                if g.run.free[k] { "Warden slain" } else { WARDENS[r] },
                18.,
                if g.run.free[k] { TEAL } else { GREY },
            );
        }
        c.icon(Glyph::Flame, v(91., 662.), 13., GOLD);
        c.bold(119., 662., "Hearth flames", 21., SILVER);
        c.right(365., 662., &format!("{} / 4", g.run.flames()), 20., GOLD);
        c.edge(73., 696., 294., FAINT);
        c.label(73., 728., "SOUL SEALS", 16., GOLD);
        for i in 0..4 {
            let p = v(91. + i as f32 * 52., 775.);
            let col = if g.run.free[keep(i)] { TEAL } else { RED };
            c.rhombus(p, 19., 1.4, col);
            c.icon(if g.run.free[keep(i)] { Glyph::Star } else { Glyph::Lock }, p, 10., col);
        }
        c.right(365., 775., &format!("{} / 4", g.run.seals()), 24., IVORY);
        c.map(BASE, Vec2::splat(SIZE), a.world(BASE) / (2. * LIMIT) + 0.5, Vec2::splat(1. / a.zoom));
        for i in 0..=8 {
            let offset = i as f32 * SIZE / 8.;
            c.edge(BASE.x, BASE.y + offset, SIZE, alpha(SILVER, 0.087));
            c.rect(BASE.x + offset, BASE.y, 1., SIZE, alpha(SILVER, 0.087));
        }
        draw_trail(c, &self.trail, MID, a.center, a.scale(), false);
        if a.zoom < 1.55 {
            for (i, xy) in
                [v(-0.54, 0.21), v(0.59, 0.23), v(0.47, -0.53), v(-0.53, -0.44)].into_iter().enumerate()
            {
                if let Some(q) = a.project(xy * LIMIT) {
                    c.center_label(q.x, q.y, &REGIONS[i].to_uppercase(), 14., alpha(IVORY, 0.67));
                }
            }
        }
        for (i, id) in w.prisons.iter().copied().enumerate() {
            if g.run.used.contains(&id) {
                continue;
            }
            if (a.zoom > 1.3 || matches!(a.selected,Target::Prison(k) if i==k))
                && let Some(q) = a.project(w.points[id].pos.flat())
            {
                c.disk(q, 11., INK);
                c.ring(q, 11., 1.2, GOLD);
                c.icon(Glyph::Ranger, q, 8.8, GOLD);
            }
        }
        for (r, stage) in g.run.hunts.iter().enumerate() {
            if (a.zoom > 1.3 || matches!(a.selected,Target::Hunt(i,_) if i==r))
                && let Some(pos) = stage.target(w, r)
                && let Some(q) = a.project(pos)
            {
                c.disk(q, 12., INK);
                c.ring(q, 12., 1.4, ICE);
                c.icon(Glyph::Horn, q, 8.5, ICE);
            }
        }
        if a.zoom > 1.85 {
            for (id, pt) in w.points.iter().enumerate() {
                if pt.kind == PointKind::Ladder
                    && let Some(q) = a.project(pt.pos.flat())
                {
                    c.disk(q, 9., DARK);
                    if matches!(a.hover, Some(Target::Lookout(i)) if i == id) {
                        c.ring(q, 12., 1.4, GOLD);
                    }
                    c.icon(Glyph::Eye, q, 8.33, if g.run.discovered.contains(&id) { TEAL } else { ICE });
                }
            }
        }
        for &id in &g.run.discovered {
            if g.run.used.contains(&id) || a.zoom < 1.7 {
                continue;
            }
            let pt = w.points[id];
            let icon = match pt.kind {
                PointKind::Relic => Glyph::Star,
                PointKind::Herb => Glyph::Herb,
                PointKind::Cache if w.letters.contains(&id) => Glyph::Letter,
                PointKind::Cache => Glyph::Cache,
                _ => continue,
            };
            if let Some(q) = a.project(pt.pos.flat()) {
                c.icon(icon, q, 8., SILVER);
            }
        }
        for &id in &g.run.camps {
            if let Some(q) = a.project(w.camps[id]) {
                c.disk(q, 8.4, DARK);
                c.icon(Glyph::Camp, q, 7.5, TEAL);
            }
        }
        for (i, s) in SITES.iter().enumerate() {
            let Some(q) = a.project(s.pos) else { continue };
            let color = site_color(g, i);
            let r = if s.kind == SiteKind::Town { 13.5 } else { 16.4 };
            if a.hover.is_some_and(|t| matches!(t,Target::Site(k) if k==i)) {
                c.diamond(q, r + 6., alpha(color, 0.43));
            }
            c.diamond(q, r + 2., INK);
            c.rhombus(q, r, 1.65, color);
            c.icon(site_icon(s.kind), q, r * 0.67, color);
            if g.run.free[i] && w.shop(i).is_some() {
                let badge = q + v(12., -10.);
                c.disk(badge, 9., INK);
                c.icon(Glyph::Shop, badge, 7., GOLD);
            }
            if !g.run.open(i) {
                c.disk(q + v(9., -9.), 7.2, DARK);
                c.icon(Glyph::Lock, q + v(9., -9.), 6., IVORY);
            }
            if (a.zoom > 1.6 || i == HOME || i == CITADEL) && q.y < MID.y + 293. && (q.x - MID.x).abs() < 258. {
                let width = c.width(s.name, Face::Bold, 17., 0.) + 13.;
                c.rect(q.x - width * 0.5, q.y + 19., width, 22., alpha(INK, 0.86));
                c.center(q.x, q.y + 30., s.name, 17., IVORY);
            }
        }
        for (r, s) in g.run.tithes.iter().enumerate() {
            if s.recovered {
                continue;
            }
            if let Some(q) = a.project(s.pos.flat()) {
                if a.hover.is_some_and(|t| matches!(t,Target::Tithe(i,_) if i==r)) {
                    c.disk(q, 16., alpha(GOLD, 0.39));
                }
                c.disk(q, 10.1, INK);
                c.ring(q, 10.2, 1.3, if s.moving() { GOLD } else { TEAL });
                c.icon(Glyph::Flame, q, 8., GOLD);
            }
        }
        if let Some(p) = a.project(g.run.target()) {
            c.rhombus(p, 21., 2.1, GOLD);
            c.rhombus(p, 24., 1., alpha(GOLD, 0.65));
        }
        if let Some(p) = a.project(g.run.pos.flat()) {
            cursor(c, p, g.run.yaw, 10., IVORY);
        }
        c.outline(BASE.x, BASE.y, SIZE, SIZE, GOLD);
        c.outline(BASE.x - 5., BASE.y - 5., SIZE + 10., SIZE + 10., FAINT);
        c.rect(BASE.x + 11., BASE.y + SIZE - 40., 126., 28., alpha(DARK, 0.89));
        c.bold(BASE.x + 24., BASE.y + SIZE - 26., &format!("N    /    {:.1}x", a.zoom), 17., IVORY);
        let target = a.hover.filter(|t| !matches!(t, Target::Pin(_))).unwrap_or(a.selected);
        let (title, tag, line, allowed) = match target {
            Target::Site(i) => {
                let s = SITES[i];
                let status = if g.run.free[i] {
                    "LIBERATED"
                } else if !g.run.open(i) {
                    "SEALED"
                } else if s.kind == SiteKind::Town {
                    "OCCUPIED"
                } else {
                    "WARD BROKEN"
                };
                (s.name, status, s.description, g.run.free[i])
            }
            Target::Tithe(r, _) if g.run.tithes[r].moving() => (
                FLAMES[r],
                "TITHE SLED",
                "Follow the moving flame. Shoot its lantern or ram the sled at full boost. Kill the escort and recover the stolen fire for +5 max health.",
                false,
            ),
            Target::Tithe(r, _) => (
                FLAMES[r],
                "STRANDED SLED",
                "Put down any surviving guards. Press {use} at the sled to send the flame to Last Hearth for +5 max health, two hides and 105 scrap.",
                false,
            ),
            Target::Hunt(r, _) => (
                LEGENDS[r].name,
                "THE OLD HUNT",
                if g.run.hunts[r].clue().is_some() {
                    "Follow the blue tracks. Use {use} at each of three signs, then hunt the beast. Read its story in the journal with J then H."
                } else if matches!(g.run.hunts[r],HuntStage::Beast{hp,..} if hp>0.) {
                    LEGENDS[r].warning
                } else {
                    "Use {use} near the kill to take the trophy. It stays with this campaign."
                },
                false,
            ),
            Target::Prison(n) => (
                SCOUTS[n],
                "CAPTIVE SCOUT",
                "Cut the bonds with {use}. The freed scout can fight alongside you. Each rescue increases your scout's health.",
                false,
            ),
            Target::Lookout(i) if g.run.discovered.contains(&i) => (
                "Wind lookout",
                "SURVEYED",
                "Travel to the deck. Turn towards your destination and press {use} to launch. Hold {sprint} to dive.",
                true,
            ),
            Target::Lookout(_) => (
                "Wind lookout",
                "UNEXPLORED",
                "Climb the ladder to tag nearby threats and open fast travel. Press {use} on the deck to launch your glider.",
                false,
            ),
            Target::Camp(_) => (
                "Hunting camp",
                "DISCOVERED",
                "A place to cook your kills and shelter between long journeys.",
                true,
            ),
            Target::Pin(_) => (
                "Waypoint",
                "CUSTOM MARK",
                "Follow the gold diamond on your compass. Select another point to move your mark.",
                false,
            ),
        };
        let pos = target.point(w);
        let x = 1128.;
        c.label(x, 177., tag, 17., if allowed { TEAL } else { RED });
        c.heading(x, 222., title, if title.len() > 17 { 26. } else { 30. }, IVORY);
        let info = if pos == self.trail.end && !self.trail.road.is_empty() {
            format!(
                "{} direct    /    {} by trail",
                distance(pos.distance(g.run.pos.flat())),
                distance(self.trail.length)
            )
        } else {
            format!("{} from here", distance(pos.distance(g.run.pos.flat())))
        };
        c.text(x, 259., &info, 21., GOLD);
        c.edge(x, 295., 389., FAINT);
        let end = c.wrapped(x, 333., &b.explain(line), 23., 371., SILVER);
        if let Target::Site(i) = target
            && let Some(boss) = SITES[i].boss()
        {
            c.label(x, end + 28., "KEEPER", 15., GREY);
            c.bold(x, end + 59., boss, 22., IVORY);
        }
        if let Target::Site(i) = target
            && SITES[i].kind == SiteKind::Town
        {
            let state = g.run.resistance[i];
            let (scrap, _) = state.bounty();
            c.label(x, 466., if g.run.free[i] { "LIBERATION" } else { "GARRISON" }, 15., GREY);
            let line = if g.run.free[i] {
                state.record().to_string()
            } else {
                match state {
                    Resistance::Unaware => format!("Unaware    /    +{scrap} scrap possible"),
                    Resistance::Alerted => format!("Stop reserves    /    +{scrap} scrap"),
                    Resistance::Reinforced => "Reserves called".into(),
                }
            };
            c.bold(x, 501., &line, 21., IVORY);
        }
        if let Target::Site(i) = target
            && w.shop(i).is_some()
        {
            if g.run.free[i] {
                self.command(
                    c,
                    v(x, 536.),
                    386.,
                    "G",
                    "Mark guns and armour shop",
                    Action::FindShop(Some(i)),
                    true,
                );
            } else {
                c.text(x, 557., "Free the town to reopen its shop.", 19., GREY);
            }
        } else {
            c.label(x, 565., "TRAVEL", 16., GOLD);
        }
        self.command(c, v(x, 598.), 386., "F", "Fast travel", Action::Travel, allowed && !g.danger());
        self.command(c, v(x, 652.), 386., "DEL", "Clear waypoint", Action::Clear, g.run.waypoint.is_some());
        if self.touch {
            c.text(x, 724., "Tap to mark   /   Pinch to zoom   /   Drag to pan", 18., SILVER);
        } else {
            c.text(x, 734., "Left click to mark   /   Right click to travel", 19., SILVER);
            c.text(x, 763., "Scroll to zoom   /   Drag to pan", 19., SILVER);
            c.text(x, 792., "C to centre   /   R to reset   /   Tab to cycle", 19., SILVER);
        }
    }
}
pub fn cursor(c: &mut Canvas, p: Vec2, yaw: f32, r: f32, col: Color) {
    let d = heading(yaw) * r;
    c.disk(p, r * 1.27, alpha(INK, 0.86));
    c.tri(p + d * 1.4, p - d * 0.7 + d.perp() * 0.82, p - d * 0.7 - d.perp() * 0.82, col);
    c.tri(p - d * 0.34, p - d * 0.7 + d.perp() * 0.82, p - d * 0.7 - d.perp() * 0.82, INK);
}
pub fn distance(d: f32) -> String {
    if d < 1000. { format!("{d:.0} m") } else { format!("{:.2} km", d / 1000.) }
}

pub(super) fn draw_trail(c: &mut Canvas, trail: &Trail, center: Vec2, origin: Vec2, scale: f32, radar: bool) {
    let (Some(&a), Some(&b)) = (trail.road.first(), trail.road.last()) else { return };
    let offset = |p: Vec2| (p - origin) * scale;
    let inside =
        |q: Vec2| if radar { q.length_squared() < 80. * 80. } else { q.abs().max_element() < SIZE * 0.5 - 3. };
    for (source, dest) in [(trail.start, a), (b, trail.end)] {
        let n = (source.distance(dest) * scale / 8.).ceil() as u32;
        for i in 1..n {
            let q = offset(source.lerp(dest, i as f32 / n as f32));
            if inside(q) {
                c.disk(center + q, 1.67, GOLD);
            }
        }
    }
    for (width, col) in [(4.8, alpha(INK, 0.75)), (2.7, GOLD)] {
        for segment in trail.road.windows(2) {
            let p = offset(segment[0]);
            let q = offset(segment[1]);
            let a = inside(p);
            let b = inside(q);
            if !a && !b {
                continue;
            }
            let (mut first, mut last) = if a { (p, q) } else { (q, p) };
            if a != b {
                let mut outside = last;
                last = first;
                for _ in 0..7 {
                    let mid = (last + outside) * 0.5;
                    if inside(mid) {
                        last = mid;
                    } else {
                        outside = mid;
                    }
                }
            }
            first += center;
            last += center;
            c.line(first, last, width, col);
            c.disk(last, width * 0.5, col);
        }
    }
}

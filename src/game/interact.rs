use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Interaction {
    Launch,
    Revive,
    Meat(usize),
    Tithe(usize),
    Talk(usize),
    Survivor(usize),
    Shop(usize),
    Drive(usize),
    Starter,
    Crew(usize),
    WatchFire(usize),
    Loot(usize),
    Weapon(usize),
    Sign(usize),
    Point(usize),
    Refill(usize),
    Takedown(usize),
}
impl Interaction {
    pub fn text(self, g: &Game, w: &World) -> String {
        match self {
            Self::Crew(0) if g.run.opening == Opening::Medic => "Give Birke the dressings".into(),
            Self::Crew(id) => format!("Talk to {}", CREW[id]),
            Self::WatchFire(_) => "Light the watch fire".into(),
            Self::Starter => "Salvage the starter    /    Cold Start".into(),
            Self::Drive(id) if !g.run.free[w.motor_pools[id].site] => {
                "Motor pool closed    /    liberate the town".into()
            }
            Self::Drive(_) if !g.run.opening.rune_ready() => "Locked    /    Track Last Hearth orders".into(),
            Self::Drive(_) if !g.run.cold_start.complete() => {
                "Snowmobile locked    /    track Cold Start".into()
            }
            Self::Drive(id) if g.run.snowmobiles[id] == Snowmobile::InTown => {
                format!("Hire snowmobile    /    from {HIRE_PRICE} scrap")
            }
            Self::Drive(id) => {
                let bike = g.run.fleet[id];
                format!("Drive {}    /    {} hull    /    paid", bike.tier.specs().name, bike.hp.ceil() as u32)
            }
            Self::Survivor(id) => format!("Talk to {}", job(id).target),
            Self::Launch => "Ride the updraft    /    launch glider".into(),
            Self::Meat(_) => "Recover bait".into(),
            Self::Revive => "Revive ranger    /    1 medkit".into(),
            Self::Tithe(r) if g.run.tithes[r].remaining() > 0 => "Slay the escort first".into(),
            Self::Tithe(r) => format!("Reclaim {}    /    +5 max health", FLAMES[r]),
            Self::Talk(id) => {
                let name = w.allies[id].given_name();
                if g.run.opening.speaker(&w.allies[id]) {
                    return format!("{name}    /    {}", g.run.opening.title());
                }
                if !g.run.cold_start.complete() && id == w.machinist() && g.run.opening.rune_ready() {
                    return "Rune    /    Cold Start".into();
                }
                if let Some(n) = g.run.giver(w, id) {
                    let action = match g.run.quest_state(w, n) {
                        QuestState::Offer => "New quest",
                        QuestState::Return => "Turn in quest",
                        _ => "Current quest",
                    };
                    format!("{action}    /    {name}")
                } else {
                    format!("Talk to {name}")
                }
            }
            Self::Shop(site) if !g.run.free[site] => "Shop closed    /    liberate the town".into(),
            Self::Shop(site) => {
                format!("Trade with {}    /    guns and armour", w.shop(site).unwrap().merchant())
            }
            Self::Sign(r) => format!("Inspect {}", g.run.hunts[r].action(r).to_lowercase()),
            Self::Weapon(id) => g.run.drops[id].prompt(&g.run),
            Self::Loot(id) if g.actors[id].quarry().is_some() => {
                format!("Dress {}    /    take trophy", g.actors[id].name())
            }
            Self::Loot(id) => {
                let kind = g.actors[id].kind;
                if kind.wild() {
                    format!("Dress {}", kind.name().to_lowercase())
                } else {
                    "Salvage the dead".into()
                }
            }
            Self::Takedown(_) => "Silent takedown".into(),
            Self::Refill(_) => "Rest and resupply".into(),
            Self::Point(i) => match w.points[i].kind {
                PointKind::Quest(id) => format!("{} {}", job(id).kind.verb(), job(id).target),
                PointKind::Prisoner(n) => format!("Free {}    /    elven scout", SCOUTS[n]),
                PointKind::Ladder => "Climb lookout".into(),
                PointKind::Fire if g.run.crew_meal(BROTH) => "Cook Hunters' broth    /    Hot Rations".into(),
                PointKind::Fire => "Cook at fire".into(),
                PointKind::Cache
                    if g.run.opening == Opening::Supplies
                        && w.points[i].pos.flat() == g.run.opening_target() =>
                {
                    "Take supplies and field dressings".into()
                }
                PointKind::Cache if w.letters.contains(&i) => "Take letter and supplies".into(),
                PointKind::Cache => "Open supply chest".into(),
                PointKind::Relic => "Take the lost relic".into(),
                PointKind::Herb => "Gather redwort".into(),
                PointKind::Barrel => "Ignite powder keg".into(),
                PointKind::Alarm(_) => "Cut alarm wire".into(),
                PointKind::Seal(CITADEL) if g.run.heart.is_some() => "Crush the Hollow King's heart".into(),
                PointKind::Seal(i) if g.run.free[i] => "Rest and resupply".into(),
                PointKind::Seal(i) if !g.run.open(i) => {
                    if i == CITADEL {
                        format!("Sealed    /    {} of 4 wardens slain", g.run.seals())
                    } else {
                        format!("Sealed    /    {} of 3 towns free", g.run.town_count(SITES[i].region))
                    }
                }
                PointKind::Seal(i) if SITES[i].kind == SiteKind::Town && g.remaining(i) > 0 => format!(
                    "Listen to the bell    /    reveal {}",
                    if g.remaining(i) == 1 { "last defender" } else { "defenders" }
                ),
                PointKind::Seal(i) if g.remaining(i) > 0 => "Bell bound    /    slay its keeper".into(),
                PointKind::Seal(_) if g.run.on_orders() => "Complete Last Hearth orders first".into(),
                PointKind::Seal(_) => "Sever the soul bell".into(),
            },
        }
    }
    pub fn usable(self, g: &Game, w: &World) -> bool {
        if let Self::Drive(id) = self {
            return g.run.free[w.motor_pools[id].site];
        }
        if let Self::Shop(site) = self {
            return g.run.free[site] && !g.motion.air;
        }
        if let Self::Tithe(r) = self {
            return g.run.tithes[r].remaining() == 0;
        }
        if let Self::Point(id) = self
            && let PointKind::Seal(s) = w.points[id].kind
        {
            return g.run.free[s] || s == CITADEL && g.run.heart.is_some() || SITES[s].kind == SiteKind::Town;
        }
        true
    }
}
impl Game {
    pub fn interaction(&self, w: &World) -> Option<Interaction> {
        if self.motion.mounted || self.motion.gliding || self.run.opening == Opening::Truck {
            return None;
        }
        let p = self.run.pos;
        let dir = self.direction();
        let mut best = f32::INFINITY;
        let mut hit = None;
        let mut consider = |kind: Interaction, q: Vec3, r: f32, priority: f32| {
            let d = q - p;
            if d.length_squared() > r * r || d.y.abs() > 2.8 {
                return;
            }
            let dot = dir.dot((q + Vec3::Y * 0.96 - self.eye()).normalize_or_zero());
            if dot < -0.16 && d.length() > 1.88 {
                return;
            }
            let mut score = d.length() * (1.12 - dot * 0.56) * priority;
            // A dropped gun at our feet shouldn't hide a quest interaction
            // we are looking straight at. Looking down still favours loot.
            if matches!(kind, Interaction::Weapon(_)) && dir.y > -0.38 {
                score = score.max(1.55);
            }
            // The two frame posts are themselves part of the bell. Test
            // sight to the near side, including when approaching end-on.
            let mut sight = q + Vec3::Y * 1.04 - self.eye();
            if matches!(kind,Interaction::Point(id) if matches!(w.points[id].kind,PointKind::Seal(_))) {
                sight = sight.normalize_or_zero() * (sight.length() - 1.97).max(0.);
            }
            if score < best && w.visible(self.eye(), self.eye() + sight) {
                hit = Some(kind);
                best = score;
            }
        };
        if let Some(ally) = &self.scout
            && ally.down()
            && ally.visible()
        {
            consider(Interaction::Revive, ally.pos, 3.4, 0.24);
        }
        for (i, d) in self.run.drops.iter().enumerate() {
            consider(Interaction::Weapon(i), d.pos, 3.75, if d.better(&self.run) { 0.52 } else { 0.97 });
        }
        for (i, b) in self.baits.iter().enumerate() {
            if !b.taken {
                consider(Interaction::Meat(i), b.pos, 3.5, 0.61);
            }
        }
        for (r, stage) in self.run.hunts.iter().enumerate() {
            if let Some(n) = stage.clue() {
                let point = w.hunt_paths[r][n];
                if point.distance_squared(p.flat()) < 18. {
                    consider(Interaction::Sign(r), w.ground(point), 3.95, 0.49);
                }
            }
        }
        for (r, haul) in self.run.tithes.iter().enumerate() {
            if !haul.moving() && !haul.recovered {
                consider(Interaction::Tithe(r), haul.pos, 4.1, if haul.remaining() == 0 { 0.51 } else { 1.4 });
            }
        }
        let opening = self.run.opening;
        if !self.motion.air
            && !opening.convoy()
            && opening != Opening::Stationed
            && p.flat().distance_squared(SITES[HOME].pos) < 32. * 32.
        {
            for id in 0..CREW.len() {
                let at = SITES[HOME].pos + opening.crew_offset(id);
                if !opening.crew_task(id) && dir.flat().dot((at - p.flat()).normalize_or_zero()) < 0.78 {
                    continue;
                }
                consider(
                    Interaction::Crew(id),
                    w.ground(at),
                    3.55,
                    if opening.crew_task(id) { 0.24 } else { 1.3 },
                );
            }
            if matches!(opening, Opening::Watch { .. }) {
                for (id, offset) in WATCH_FIRES.into_iter().enumerate() {
                    if !opening.fire_lit(id) {
                        let at = SITES[HOME].pos + offset;
                        let near = (p.flat() - at).normalize_or_zero() * 0.72;
                        consider(Interaction::WatchFire(id), w.ground(at + near), 3., 0.32);
                    }
                }
            }
        }
        for (i, pt) in w.near_points(p.flat(), 6.2) {
            if self.run.used.contains(&i) || matches!(pt.kind,PointKind::Alarm(s) if self.run.free[s]) {
                continue;
            }
            if pt.kind == PointKind::Ladder && !self.motion.air {
                let center = pt.pos.flat() + heading(pt.yaw) * 2.88;
                if (p.y - w.height(center) - DECK).abs() < 0.1 && p.flat().distance(center) <= 2.5 {
                    return Some(Interaction::Launch);
                }
            }
            let r = if matches!(pt.kind, PointKind::Seal(_)) { 5.1 } else { 3.62 };
            let priority = if (opening == Opening::Supplies || opening == Opening::Broth)
                && pt.pos.flat() == self.run.opening_target()
            {
                0.24
            } else if matches!(pt.kind, PointKind::Prisoner(_) | PointKind::Quest(_)) {
                0.43
            } else {
                1.
            };
            consider(Interaction::Point(i), pt.pos, r, priority);
        }
        for shop in &w.shops {
            consider(Interaction::Shop(shop.site), shop.counter(), 3.65, 0.86);
        }
        if !self.motion.air && w.dungeon_at(self.run.pos).is_none() {
            if self.run.cold_start == ColdStart::Searching {
                let at = self.run.cold_start.target();
                if p.flat().distance_squared(at) < 16. {
                    consider(Interaction::Starter, w.ground(at), 3.8, 0.5);
                }
            }
            for (i, pos, _) in self.run.parked_machines(w) {
                consider(Interaction::Drive(i), pos, 3.55, 0.89);
            }
        }
        for (i, a) in w.allies.iter().enumerate() {
            if self.run.free[a.site] && a.pos.distance_squared(p.flat()) < 19. {
                let quest = opening.speaker(a)
                    || opening.rune_ready() && !self.run.cold_start.complete() && i == w.machinist();
                consider(Interaction::Talk(i), w.ground(a.pos), 4.25, if quest { 0.37 } else { 1.03 });
            }
        }
        for (n, &q) in w.shelters.iter().enumerate() {
            if q.distance_squared(p) < 15.
                && let Some(id) = self.returned(w, n)
            {
                consider(Interaction::Survivor(id), q, 3.8, 1.14);
            }
        }
        if p.flat().distance(SITES[0].pos) < 72. {
            consider(Interaction::Refill(HOME), w.ground(SITES[0].pos + vec2(7., -9.)), 3.3, 1.1);
        }
        for &i in &self.active {
            let a = &self.actors[i];
            if a.hp <= 0. && !a.looted && a.death_age < 190. {
                consider(Interaction::Loot(i), a.pos, 3.75, 0.94);
            } else if a.alive() && !a.aware() && !a.kind.wild() && !a.kind.boss() {
                consider(Interaction::Takedown(i), a.pos, 2.72, 0.24);
            }
        }
        hit.filter(|action| {
            !opening.convoy()
                || matches!(
                    action,
                    Interaction::Weapon(_)
                        | Interaction::Loot(_)
                        | Interaction::Takedown(_)
                        | Interaction::Meat(_)
                )
        })
    }
    pub fn update_interactions(&mut self, w: &World, pressed: bool) {
        self.prompt = self.interaction(w);
        if !pressed || self.run.hp <= 0. || self.signal != Signal::None {
            return;
        }
        if self.motion.mounted {
            self.dismount(w);
            return;
        }
        let Some(action) = self.prompt else { return };
        if !action.usable(self, w) {
            self.cue(Sound::Click);
            return;
        }
        self.prompt = None;
        match action {
            Interaction::Drive(i) => self.request_machine(w, i),
            Interaction::Starter => self.recover_starter(),
            Interaction::Crew(id) => self.speak_crew(id),
            Interaction::WatchFire(id) => self.light_watch(w, id),
            Interaction::Talk(i) if self.run.opening.speaker(&w.allies[i]) && !self.motion.air => {
                self.start_order(w)
            }
            Interaction::Talk(i) if !self.run.opening.rune_ready() && i == w.machinist() => {
                self.say(
                    "Rune  /  Machinist",
                    "Get the crew settled and light both watch fires. Then we'll talk machines.",
                );
                self.track_cold_start();
            }
            Interaction::Talk(i)
                if !self.run.cold_start.complete() && i == w.machinist() && !self.motion.air =>
            {
                self.hands.laser = None;
                self.dialogue = None;
                self.signal = Signal::Machinist;
            }
            Interaction::Survivor(id) => {
                self.say(job(id).target, STORIES[id / JOBS].homecoming);
                self.cue(Sound::Page);
            }
            Interaction::Launch => {
                self.hands = Hands::default();
                self.motion.air = true;
                self.motion.gliding = true;
                self.motion.velocity = (heading(self.run.yaw) * 9.).at(54.);
                self.run.pitch = self.run.pitch.clamp(-0.36, 0.15);
                self.burst(self.eye(), Vec3::new(0.18, 1.31, 1.09), 31, 0.054, 5.6);
                self.cue(Sound::Travel);
            }
            Interaction::Revive => self.revive(w),
            Interaction::Meat(i) => {
                self.baits.remove(i);
                self.run.meat += 1;
                self.cue(Sound::Pickup);
                self.message("+1 meat");
            }
            Interaction::Tithe(r) => self.take_flame(r),
            Interaction::Sign(r) => self.examine(w, r),
            Interaction::Shop(site) => {
                self.hands.laser = None;
                self.signal = Signal::Shop(site);
            }
            Interaction::Talk(i) => {
                let ally = &w.allies[i];
                let line = if ally.site == HOME { self.hearth_line(w, ally) } else { ally.line };
                self.say(ally.name, line);
                if let Some(n) = self.run.giver(w, i)
                    && !self.motion.air
                {
                    self.hands.laser = None;
                    self.signal = Signal::Quest(n);
                }
                self.cue(Sound::Page);
            }
            Interaction::Weapon(i) => self.collect_weapon(i),
            Interaction::Loot(i) => {
                let kind = self.actors[i].kind;
                self.actors[i].looted = true;
                self.cue(Sound::Pickup);
                if kind.wild() {
                    let (meat, hides) = match kind {
                        Kind::Hare => (1, 1),
                        Kind::Bear => (5, 4),
                        Kind::Stag => (3, 2),
                        _ => (2, 2),
                    };
                    let mult = if self.run.has(Skill::Butcher) { 2 } else { 1 };
                    self.run.meat += meat * mult;
                    self.run.hides += hides * mult;
                    self.run.stats.harvested += 1;
                    if let Some(r) = self.actors[i].quarry() {
                        self.take_trophy(r);
                    }
                    self.xp(24);
                    self.message(format!("+{} meat    +{} hides", meat * mult, hides * mult));
                } else {
                    self.salvage(7);
                }
                self.save_due = true;
            }
            Interaction::Takedown(id) => {
                self.hands.melee = 0.5;
                self.cue(Sound::Knife);
                self.hit_actor(w, id, self.actors[id].max_hp(), false, self.actors[id].center());
            }
            Interaction::Refill(_) => self.refill(),
            Interaction::Point(id) => {
                let pt = w.points[id];
                match pt.kind {
                    PointKind::Quest(_) => self.take_quest_point(w, id),
                    PointKind::Prisoner(n) => self.rescue(w, id, n),
                    PointKind::Ladder => self.climb(w, id),
                    PointKind::Fire => {
                        self.signal = Signal::Cook;
                        self.cue(Sound::Page);
                    }
                    PointKind::Seal(CITADEL) if self.run.heart.is_some() => self.strike_heart(w, HEART_HP),
                    PointKind::Seal(s) if self.run.free[s] => self.refill(),
                    PointKind::Seal(s) if self.remaining(s) > 0 => {
                        // Every defender is bound to this particular bell.
                        // Listening from inside the garrison reveals their
                        // position without waking an unaware patrol.
                        for a in &mut self.actors {
                            if a.group.site() == Some(s) && a.alive() {
                                a.tagged = a.tagged.max(24.);
                            }
                        }
                        self.cue(Sound::Pulse);
                        self.message("Bound souls revealed    /    24 seconds");
                    }
                    PointKind::Seal(s) => self.liberate(s),
                    PointKind::Alarm(s) => self.cut_alarm(s, id),
                    PointKind::Barrel => {
                        self.run.used.insert(id);
                        self.projectiles.push(Projectile {
                            kind: Missile::Grenade,
                            pos: pt.pos + Vec3::Y * 0.36,
                            velocity: Vec3::ZERO,
                            life: 2.2,
                            damage: 235.,
                            radius: 8.,
                        });
                        self.cue(Sound::Click);
                        self.message("Fuse lit     /     take cover");
                    }
                    PointKind::Herb | PointKind::Cache | PointKind::Relic => {
                        self.run.used.insert(id);
                        self.cue(Sound::Pickup);
                        match pt.kind {
                            PointKind::Herb => {
                                self.run.herbs += 2;
                                self.message("+2 redwort    /    cook at a fire");
                            }
                            PointKind::Cache => {
                                // Enough for either the first gun or the first
                                // suit when combined with the starting purse.
                                let scrap = if pt.pos.flat().distance_squared(SITES[HOME].pos) < 12. * 12. {
                                    60
                                } else {
                                    38
                                };
                                self.run.scrap += scrap;
                                self.run.ammo(0.57);
                                self.run.kits = (self.run.kits + 1).min(self.run.max_kits());
                                self.run.grenades = (self.run.grenades + 1).min(self.run.max_grenades());
                                self.run.stats.caches += 1;
                                self.take_dressings(pt.pos.flat());
                                self.xp(25);
                                self.message(format!("+{scrap} scrap    /    ammunition and supplies"));
                                if let Some(letter) = w.letters.iter().position(|&k| k == id) {
                                    self.run.last_letter = Some(letter);
                                    self.cue(Sound::Secret);
                                    self.xp(47);
                                    let n = w.letters.iter().filter(|i| self.run.used.contains(i)).count();
                                    if n == TOWNS {
                                        self.run.scrap += 250;
                                        self.xp(240);
                                        self.announce(
                                            "The last post",
                                            "+250 SCRAP     /     +240 XP     /     J   THEN   TAB",
                                        );
                                    } else {
                                        self.message(format!(
                                            "Letter recovered    {n} / {TOWNS}    [J] then [Tab]"
                                        ));
                                    }
                                }
                            }
                            _ => {
                                self.run.stats.relics += 1;
                                self.run.scrap += 60;
                                self.xp(130);
                                self.cue(Sound::Secret);
                                self.announce("Lost relic", "+130 XP     /     +60 SCRAP");
                            }
                        }
                        self.save_due = true;
                    }
                }
            }
        }
    }
    fn hearth_line(&self, w: &World, ally: &Ally) -> &'static str {
        let r = &self.run;
        let letter = r.used.contains(&w.letters[0]);
        match ally.given_name() {
            "Yrsa" if letter && r.free[1] => {
                "He could barely hold a pen with that hand. He wrote my name anyway. Thank you for bringing him home."
            }
            "Yrsa" if letter => "I know this hand. Find Hal by the mill. He'd want me to ask you to be quick.",
            "Yrsa" if r.free[1] => {
                "I went to Briar's End. His grave was open. If he left a letter, the last post will be in a hall chest."
            }
            "Edda" if r.hunts.iter().all(|h| *h == HuntStage::Taken) => {
                "All four trophies by the fire. I thought the old hunters made up the ninth hare to scare me into bed."
            }
            "Edda" if r.stats.meals > 0 => {
                "Look up the Old Hunt in your journal. J, then H. You can still find their tracks in the deep snow."
            }
            "Tove" if r.scout.is_some() => {
                "Our scouts will hold fire while you're crouched. If one goes down, get close and give them a medkit."
            }
            "Rune" if r.free[CITADEL] => {
                "I've forgotten the orders for the morning watch. My father used to say them when the sun was up."
            }
            "Haakon" if r.towns() > 0 => {
                "A light for each free bell. You can come straight back to our fires from the atlas once the dead lose your scent."
            }
            "Kari" if r.flames() == 4 => {
                "You brought the four hearth flames back. Feel the iron in the gate. It's warm to the touch."
            }
            "Kari" if r.flames() > 0 => {
                "Each light you bring us holds the soul of an elf Santa took for his tithe. Look up when you leave by the north gate."
            }
            "Kari" if r.free[CITADEL] => {
                "I woke to the sound of water dripping off the eaves. I haven't the words to put it in a song yet."
            }
            "Tor" if r.free[CITADEL] => "The King is dead. The names on his list are our own again.",
            "Tor" if r.seals() == 4 => {
                "Head for the Crown of Midnight. Watch for the black sleigh. Run across its path when the red rails appear."
            }
            _ => ally.line,
        }
    }
    pub fn climb(&mut self, w: &World, id: usize) {
        let pt = w.points[id];
        let p = pt.pos.flat() + heading(pt.yaw) * 2.88;
        self.run.pos = w.ground(p) + Vec3::Y * DECK;
        self.run.yaw = pt.yaw;
        self.run.pitch = -0.19;
        self.motion.air = false;
        self.motion.velocity = Vec3::ZERO;
        if self.run.discovered.insert(id) {
            self.cue(Sound::Secret);
            self.xp(50);
            self.save_due = true;
        } else {
            self.cue(Sound::Land);
        }
        for (other, point) in w.near_points(p, 384.) {
            if matches!(point.kind, PointKind::Herb | PointKind::Cache | PointKind::Relic) {
                self.run.discovered.insert(other);
            }
        }
        for &id in &self.active {
            let a = &mut self.actors[id];
            if a.alive() && a.pos.flat().distance_squared(p) < 245. * 245. {
                a.tagged = a.tagged.max(39.);
            }
        }
        self.message("Valley surveyed    /    lookout open for fast travel");
    }
    fn refill(&mut self) {
        self.run.provision();
        self.message("Health and ammunition restored");
        self.cue(Sound::Heal);
        self.save_due = true;
    }
    pub fn cut_alarm(&mut self, site: usize, id: usize) {
        if !self.run.free[site] && self.run.used.insert(id) {
            self.alarm[site] = 0.;
            self.run.stats.alarms += 1;
            self.alarm_town = None;
            self.cue(Sound::Click);
            self.xp(40);
            self.message("Alarm silenced    /    +40 XP");
            self.save_due = true;
        }
    }
    pub fn liberate(&mut self, i: usize) {
        if self.run.free[i] || !self.run.open(i) || i == CITADEL && self.run.heart.is_some() {
            return;
        }
        if self.run.on_orders() {
            self.track_cold_start();
            return;
        }
        let s = SITES[i];
        self.run.free[i] = true;
        self.run.visited[i] = true;
        let tracked = self.run.tracking();
        if tracked.is_none_or(|n| self.run.quests[n].destination == Some(i)) {
            self.run.waypoint = None;
        }
        self.alarm[i] = 0.;
        self.alarm_town = None;
        self.cue(Sound::Bell);
        self.save_due = true;
        self.run.provision();
        self.run.scrap += 90;
        self.xp(170);
        self.combat = 0.;
        self.motion.shield = 4.5;
        match s.kind {
            SiteKind::Town => {
                self.message("Shop open    /    guns and armour for sale");
                let outcome = self.run.resistance[i];
                let (scrap, xp) = outcome.bounty();
                self.run.scrap += scrap;
                if xp > 0 {
                    self.xp(xp);
                }
                self.announce(s.name, format!("TOWN LIBERATED     /     {}", outcome.record().to_uppercase()));
                self.message(if scrap > 0 {
                    format!("Fast travel unlocked    /    +{scrap} scrap    +{xp} XP bonus")
                } else {
                    "Fast travel unlocked".into()
                });
                if self.run.town_count(s.region) == 3 {
                    let boss = keep(s.region);
                    self.run.waypoint.get_or_insert(Waypoint::Site(boss));
                    self.say(
                        "Yrsa  /  Field report",
                        format!(
                            "The ward is down. {} waits for you at {}.",
                            WARDENS[s.region], SITES[boss].name
                        ),
                    );
                } else {
                    self.message(format!(
                        "{}     /     {} of 3 towns free",
                        REGIONS[s.region],
                        self.run.town_count(s.region)
                    ));
                }
                self.quest_bell(i);
                let who = survivor(i).0.split_whitespace().next().unwrap();
                self.message(format!("Town quests    /    Speak to {who} at the gold quill"));
            }
            SiteKind::Keep => {
                let id = FIRST_RELIC + s.region;
                let level = self.run.relic_level(s.region);
                self.run.acquire(id, level);
                self.run.stow(id);
                self.announce(
                    REGIONS[s.region],
                    format!("REGION FREED     /     {} OF 4 SEALS BROKEN", self.run.seals()),
                );
                self.message(format!(
                    "{}    /    LV {}    /    [I] arsenal",
                    WEAPONS[id].name, self.run.gun_levels[id]
                ));
                if self.run.seals() == 4 {
                    self.run.waypoint.get_or_insert(Waypoint::Site(CITADEL));
                    self.say("Yrsa  /  Final order","The four bells have fallen silent. Santa can bleed again. Ride to the Crown of Midnight.");
                }
            }
            SiteKind::Throne => {
                self.cue(Sound::Victory);
                self.run.hp = self.run.max_hp();
                self.signal = Signal::Victory;
            }
            _ => (),
        }
        // A dead keeper releases every soul tethered to the keep.
        for a in &mut self.actors {
            if a.group.site() == Some(i) || a.group.pacified(&self.run) {
                a.enabled = false;
            }
        }
        self.projectiles
            .retain(|p| matches!(p.kind, Missile::Grenade | Missile::Shell | Missile::Bait | Missile::Stone));
        self.hazards.clear();
        self.processions.clear();
        self.nearest_boss = None;
    }
}

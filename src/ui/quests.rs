use super::*;

pub(super) fn place_icon(loc: Location) -> Glyph {
    if loc.underground() { Glyph::Vault } else { Glyph::Pennant }
}

pub(super) fn objective_icon(kind: Errand) -> Glyph {
    match kind {
        Errand::Slay => Glyph::Skull,
        Errand::Recover => Glyph::Letter,
        Errand::Rescue => Glyph::Ranger,
        Errand::Sever => Glyph::Bolt,
    }
}

fn location(g: &Game, n: usize) -> (Glyph, &'static str, &'static str) {
    let k = g.run.quests[n].stage;
    if k >= JOBS {
        (Glyph::Tower, "LIBERATION", SITES[g.run.next_town(n)].name)
    } else {
        let j = job(n * JOBS + k);
        (place_icon(j.location), if j.location.underground() { "DUNGEON" } else { "OPEN AIR" }, j.place)
    }
}

fn order_text(g: &Game, w: &World, n: usize) -> String {
    let k = g.run.quests[n].stage;
    if k >= JOBS && g.run.free[g.run.next_town(n)] {
        "All towns liberated".into()
    } else if k >= JOBS {
        format!("Liberate {}", SITES[g.run.next_town(n)].name)
    } else {
        g.run.job_goal(w, n * JOBS + k)
    }
}

fn brief(g: &Game, w: &World, n: usize) -> &'static str {
    let k = g.run.quests[n].stage;
    if k >= JOBS && g.run.free[g.run.next_town(n)] {
        "Every soul bell in the towns has fallen silent. You opened the road before I could ask. Take what we set aside for the march."
    } else if k >= JOBS {
        STORIES[n].rally
    } else if g.run.quest_state(w, n) == QuestState::Return {
        job(n * JOBS + k).thanks
    } else {
        job(n * JOBS + k).request
    }
}

fn tip(g: &Game, w: &World, n: usize) -> &'static str {
    let k = g.run.quests[n].stage;
    if k >= JOBS {
        if g.run.free[g.run.next_town(n)] {
            "Already liberated. Collect your reward here."
        } else {
            "Clear the garrison and sever the soul bell. The reward is paid there."
        }
    } else if g.run.job_done(w, n * JOBS + k) {
        if g.run.quests[n].accepted {
            "Objective complete. Your reward is ready."
        } else {
            "Already done. Accept and speak again to collect your reward."
        }
    } else {
        match job(n * JOBS + k).kind {
            Errand::Sever => "Shoot the three red cores or break them by hand.",
            Errand::Rescue => "Get close and cut the captive's bonds.",
            Errand::Slay => "Hunt down the marked officer. A kill by your allies counts.",
            Errand::Recover => "Look for the gold case and take its contents.",
        }
    }
}

impl Ui {
    pub(super) fn speaker_frame(&self, c: &mut Canvas, giver: &Ally) {
        let town = SITES[giver.site].name;
        let p = -c.origin;
        c.fade(v(492., p.y), v(302., c.screen.y), alpha(INK, 0.), alpha(INK, 0.962), true);
        c.rect(794., p.y, 806. + c.origin.x, c.screen.y, alpha(INK, 0.962));
        c.fade(v(p.x, 489.), v(794. + c.origin.x, 411. + c.origin.y), alpha(INK, 0.), alpha(INK, 0.99), false);
        c.crest(v(96., 91.), 31., GOLD);
        c.label(103., 729., &town.to_uppercase(), 18., GOLD);
        c.heading(102., 778., giver.name, 34., IVORY);
        c.edge(103., 824., 511., FAINT);
    }

    pub(super) fn conversation(&mut self, c: &mut Canvas, g: &Game, w: &World, n: usize) {
        let r = &g.run;
        let k = r.quests[n].stage;
        let giver = &w.allies[w.speaker(n, k)];
        let state = r.quest_state(w, n);
        let (icon, area, place) = location(g, n);
        let (scrap, xp) = r.quest_reward(n);
        self.speaker_frame(c, giver);
        let x = 814.;
        c.icon(Glyph::Quill, v(x + 13., 119.), 17., GOLD);
        c.label(x + 54., 119., &format!("TOWN QUEST     /     {} OF {CHAPTER}", k + 1), 17., GOLD);
        c.heading(x, 189., r.quest_title(n), 43., IVORY);
        c.edge(x, 235., 680., FAINT);
        c.wrapped(x, 281., brief(g, w, n), 26., 679., SILVER);
        c.icon(icon, v(x + 22., 456.), 21., GOLD);
        c.label(x + 65., 437., area, 15., GOLD);
        c.bold(x + 65., 474., place, 26., IVORY);
        c.heading(x, 545., &order_text(g, w, n), 28., IVORY);
        c.wrapped(x, 591., tip(g, w, n), 20., 673., SILVER);
        c.edge(x, 659., 680., FAINT);
        c.icon(Glyph::Coin, v(x + 11., 700.), 11., GOLD);
        c.bold(x + 38., 700., &format!("{scrap} scrap     /     {xp} XP"), 21., GOLD);
        let action = match state {
            QuestState::Underway => "Track quest",
            QuestState::Return => "Collect reward",
            _ if k == JOBS && r.free[r.next_town(n)] => "Confirm liberation",
            _ => "Accept quest",
        };
        self.command(c, v(x, 766.), 388., "Enter", action, Action::ConfirmQuest, true);
        self.command(c, v(x + 410., 766.), 268., "Esc", "Leave", Action::Back, true);
    }

    pub(super) fn quest_log(&mut self, c: &mut Canvas, g: &Game, w: &World) {
        self.frame(c, g);
        let r = &g.run;
        c.label(93., 159., "THE TWELVE TOWNS", 16., GOLD);
        c.right(561., 159., &format!("{} / {} quests", r.quest_count(), CHAPTER * TOWNS), 20., SILVER);
        for (i, q) in r.quests.iter().enumerate() {
            let site = town_site(i);
            let active = i == self.selected;
            let y = 210. + i as f32 * 52.;
            let (icon, col) = match r.quest_state(w, i) {
                QuestState::Occupied => (Glyph::Lock, GREY),
                QuestState::Offer => (Glyph::Quill, GOLD),
                QuestState::Return => (Glyph::Quill, TEAL),
                QuestState::Complete => (Glyph::Crown, TEAL),
                QuestState::Underway => (Glyph::Pin, GOLD),
            };
            if active {
                c.fade(v(80., y - 24.), v(491., 48.), alpha(WINE, 0.73), alpha(WINE, 0.01), true);
                c.rect(80., y - 23., 3., 46., GOLD);
            } else if self.hovered == Some(Action::Choice(i)) {
                c.rect(80., y - 24., 491., 48., alpha(GREY, 0.19));
            }
            c.icon(icon, v(113., y), 12., col);
            c.bold(148., y, SITES[site].name, 23., if active { IVORY } else { SILVER });
            if r.tracking() == Some(i) {
                c.label(348., y, "TRACKED", 13., GOLD);
            }
            c.right(556., y, &format!("{} / {CHAPTER}", q.stage), 21., col);
            if i % 3 == 2 && i != TOWNS - 1 {
                c.edge(86., y + 26., 474., FAINT);
            }
            self.button(v(80., y - 24.), v(491., 48.), Action::Choice(i));
        }

        let n = self.selected;
        let state = r.quest_state(w, n);
        let site = town_site(n);
        let k = r.quests[n].stage;
        let town = SITES[site];
        let x = 645.;
        c.label(x, 167., &REGIONS[n / 3].to_uppercase(), 17., GOLD);
        c.heading(x, 225., town.name, 39., IVORY);
        let (header, body) = match state {
            QuestState::Occupied => (
                "TOWN UNDER OCCUPATION".into(),
                "Kill the garrison, then sever the soul bell. Two survivors will offer work around this town. Find the gold quill near the bell.",
            ),
            QuestState::Complete => ("THE ROAD IS OPEN".into(), STORIES[n].line),
            _ => {
                let speaker = &w.allies[w.speaker(n, k)];
                (speaker.name.to_uppercase(), brief(g, w, n))
            }
        };
        c.label(x, 293., &header, 17., if state == QuestState::Complete { TEAL } else { GOLD });
        c.wrapped(x, 339., body, 23., 568., SILVER);
        let target = g.quest_target(w, n);
        let center = v(1372., 281.);
        let scale = target.distance(town.pos).max(350.) * 0.72;
        let mid = (target + town.pos) * 0.5;
        let project = |p: Vec2| center + (p - mid) * 113. / scale;
        c.radar(center, 114., mid / (2. * LIMIT) + 0.5, scale / (2. * LIMIT));
        c.ring(center, 115., 1.6, GOLD);
        c.ring(center, 120., 1., FAINT);
        c.line(project(town.pos), project(target), 2., GOLD);
        for (p, icon, col) in [(town.pos, Glyph::Tower, IVORY), (target, Glyph::Pin, GOLD)] {
            c.disk(project(p), 15., INK);
            c.icon(icon, project(p), 11., col);
        }
        c.center(1372., 432., &atlas::distance(r.pos.flat().distance(target)), 20., IVORY);
        c.edge(x, 466., 855., FAINT);
        for stage in 0..CHAPTER {
            let y = 505. + stage as f32 * 46.;
            let (icon, title, place) = if stage < JOBS {
                let j = job(n * JOBS + stage);
                (place_icon(j.location), j.title, j.place)
            } else {
                (
                    Glyph::Tower,
                    "The next bell",
                    if stage <= k { SITES[r.next_town(n)].name } else { "Liberation" },
                )
            };
            let done = stage < k;
            let now = stage == k && r.free[site];
            let col = if done {
                TEAL
            } else if now {
                GOLD
            } else {
                GREY
            };
            if now {
                c.fade(v(x - 9., y - 21.), v(853., 42.), alpha(GOLD, 0.16), alpha(GOLD, 0.01), true);
            }
            c.icon(icon, v(x + 13., y), 11., col);
            c.bold(x + 44., y, title, 22., if now { IVORY } else { col });
            c.text(x + 425., y, place, 21., if now { IVORY } else { SILVER });
            let status = if done {
                "Complete"
            } else if now {
                match state {
                    QuestState::Offer => "Available",
                    QuestState::Return => "Turn in",
                    _ => "Active",
                }
            } else {
                "Locked"
            };
            c.right(1496., y, status, 20., col);
        }
        c.edge(x, 731., 855., FAINT);
        c.bold(x, 775., &r.quest_goal(w, n), 25., IVORY);
        if k < CHAPTER && r.free[site] {
            let (scrap, xp) = r.quest_reward(n);
            c.right(1496., 775., &format!("{scrap} scrap    /    {xp} XP"), 20., GOLD);
        }
        self.command(
            c,
            v(346., 843.),
            395.,
            "Enter",
            if matches!(state, QuestState::Occupied | QuestState::Complete) {
                "Mark town"
            } else {
                "Track quest"
            },
            Action::ConfirmQuest,
            true,
        );
        c.right(1502., 866., "Take quests and collect rewards in town.", 20., SILVER);
    }
}

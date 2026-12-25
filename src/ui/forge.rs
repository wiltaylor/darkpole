use super::*;

#[derive(Default)]
pub(super) struct Workbench {
    pub id: usize,
    turn: Vec2,
    drag: Option<Vec2>,
    auto: bool,
}

impl Ui {
    fn preview_kit(&self) -> Kit {
        Kit::options(WEAPONS[self.forge.id].style)[self.selected]
    }
    pub fn scene(&self, w: &World, g: &Game, cam: Camera) -> crate::render::Scene {
        use crate::render;
        if self.page == Classes {
            render::class_preview(cam.aspect, self.time, self.restart.class)
        } else if self.page == Progression {
            render::class_preview(cam.aspect, self.time, Some(g.run.class()))
        } else if self.page == Biomes {
            render::enemy_portrait(cam.aspect, self.time, BIOMES[self.selected])
        } else if let Conversation(n) = self.page {
            render::conversation(w, g, cam, self.time, w.speaker(n, g.run.quests[n].stage))
        } else if let Hire(id) = self.page {
            render::machine_preview(cam.aspect, self.time, id, TIERS[self.selected])
        } else if self.page == Machinist {
            render::conversation(w, g, cam, self.time, w.machinist())
        } else if self.page == Hunts {
            render::hunt_portrait(cam.aspect, self.time, self.selected)
        } else if matches!(self.page, Trade(_) | Outfit) {
            render::stock_preview(cam.aspect, self.time, &g.run, self.stock(), self.shop.angle(self.time))
        } else if self.page == Bench {
            let state = &self.forge;
            let gun = g.run.fitted(state.id, self.preview_kit());
            let angle = if state.auto { v((self.time * 0.62).sin() * 0.294, 0.) } else { state.turn };
            render::workbench(cam.aspect, self.time, gun, g.run.ranks[state.id].max(1), angle)
        } else if self.title_scene() {
            render::title(w, self.time, cam.aspect)
        } else {
            render::play(w, g, cam)
        }
    }
    pub(crate) fn inspect(&mut self, g: &mut Game, id: usize) {
        self.open(Bench, g);
        self.forge = Workbench { id, auto: true, ..Default::default() };
        self.selected = Kit::options(WEAPONS[id].style)
            .iter()
            .position(|kit| *kit == g.run.fittings[id].installed)
            .unwrap_or(0);
    }
    pub(super) fn leave_bench(&mut self, g: &mut Game) {
        let slot = self.equipped;
        self.open(Arsenal, g);
        self.selected = self.forge.id;
        self.equipped = slot;
    }
    pub(super) fn install(&mut self, g: &mut Game) {
        let id = self.forge.id;
        let kit = self.preview_kit();
        if g.run.ranks[id] > 0 && g.run.fittings[id].installed == kit {
            return;
        }
        match g.run.fit(id, kit) {
            Ok(()) => {
                if id == g.run.weapon() {
                    g.weapon_changed();
                }
                g.save_due = true;
                g.cue(Sound::Reload);
                self.hint(format!("{}    /    {} fitted", g.run.issued(id).name, kit.name()));
            }
            Err(hint) => {
                self.hint(hint);
                g.cue(Sound::Click);
            }
        }
    }
    pub(super) fn forge_input(&mut self, cmd: &Commands, dx: i32, confirm: bool) -> Option<Action> {
        if cmd.key(Key::Tab) {
            return Some(Action::Back);
        }
        if confirm {
            return Some(Action::Fit);
        }
        if cmd.key(Key::KeyQ) {
            return Some(Action::NextGun(-1));
        }
        if cmd.key(Key::KeyR) {
            return Some(Action::NextGun(1));
        }
        let p = &cmd.pointer;
        let bench = &mut self.forge;
        if bench.auto {
            bench.turn = v((self.time * 0.62).sin() * 0.294, 0.);
        }
        if dx != 0 {
            bench.auto = false;
            bench.turn.x += dx as f32 * 0.38;
        }
        if p.click && (70.0..1000.).contains(&p.pos.x) && (218.0..703.).contains(&p.pos.y) {
            bench.auto = false;
            bench.drag = Some(p.pos);
        }
        if let Some(last) = bench.drag {
            let delta = p.pos - last;
            bench.turn += delta * 0.008;
            bench.turn.y = bench.turn.y.clamp(-1.46, 1.46);
            bench.drag = p.held.then_some(p.pos);
        }
        if p.right {
            bench.auto = true;
            bench.drag = None;
        }
        None
    }
    pub(super) fn draw_bench(&mut self, c: &mut Canvas, g: &Game) {
        let run = &g.run;
        let id = self.forge.id;
        let set = run.fittings[id];
        let rank = run.ranks[id];
        let kit = self.preview_kit();
        let gun = run.fitted(id, kit);
        let base = run.configured(id);
        let w = run.issued(id);
        let start = -c.origin;
        c.fade(start, v(c.screen.x, c.origin.y + 261.), INK, alpha(INK, 0.), false);
        c.fade(v(start.x, 644.), v(c.screen.x, c.origin.y + 256.), alpha(INK, 0.), INK, false);
        c.fade(v(923., start.y), v(145., c.screen.y), alpha(INK, 0.), alpha(INK, 0.96), true);
        c.rect(1068., start.y, c.screen.x - 1068. + c.origin.x, c.screen.y, alpha(INK, 0.96));
        c.edge(67., 119., 1466., FAINT);
        c.edge(67., 836., 1466., FAINT);
        c.crest(v(99., 76.), 34., GOLD);
        c.heading(159., 78., "Gunsmith", 41., IVORY);
        c.right(1518., 79., &format!("{} scrap     /     {} hides", run.scrap, run.hides), 22., GOLD);
        c.label(
            80.,
            165.,
            &format!(
                "{:02}   /   {WEAPON_COUNT}        {}   /   LV {}",
                id + 1,
                w.class.to_uppercase(),
                run.preview_level(id)
            ),
            17.,
            GOLD,
        );
        c.heading(76., 221., w.name, 47., IVORY);
        if rank == 0 {
            c.label(799., 165., "PREVIEW", 17., GREY);
        } else {
            for j in 0..3 {
                let p = v(898. + j as f32 * 25., 166.);
                c.rhombus(p, 9., 1.5, if j < rank { GOLD } else { FAINT });
                if j < rank {
                    c.diamond(p, 5.1, GOLD);
                }
            }
        }
        c.label(1082., 168., "FIELD KITS", 18., GOLD);
        c.right(1518., 170., "Fit one per weapon", 19., GREY);
        for (index, option) in Kit::options(w.style).into_iter().enumerate() {
            let y = 199. + index as f32 * 67.;
            let on = index == self.selected;
            let installed = option == set.installed;
            let left = 1081.;
            if on {
                c.fade(v(left, y), v(439., 58.), alpha(WINE, 0.72), alpha(WINE, 0.06), true);
                c.rect(left, y, 2.4, 58., GOLD);
            }
            let col = if on {
                IVORY
            } else if self.hovered == Some(Action::Choice(index)) {
                GOLD
            } else {
                SILVER
            };
            let pos = v(left + 24., y + 29.);
            if installed {
                c.rhombus(pos, 9., 1.45, TEAL);
                c.diamond(pos, 4., TEAL);
            } else {
                c.diamond(pos, 4., if on { GOLD } else { FAINT });
            }
            c.bold(left + 51., y + 29., option.name(), 23., col);
            let tag = if installed {
                "FITTED"
            } else if set.has(option) {
                "OWNED"
            } else {
                "CRAFT"
            };
            c.right(
                1509.,
                y + 29.,
                if rank == 0 { "LOCKED" } else { tag },
                17.,
                if rank == 0 {
                    GREY
                } else if installed {
                    TEAL
                } else if on {
                    GOLD
                } else {
                    GREY
                },
            );
            c.edge(left, y + 61., 438., alpha(FAINT, 0.62));
            self.button(v(left, y), v(440., 64.), Action::Choice(index));
        }
        c.heading(1081., 576., kit.name(), 30., IVORY);
        c.wrapped(1081., 626., kit.description(), 22., 431., SILVER);
        let (scrap, hides) = kit.cost();
        let word = if rank == 0 {
            if id >= FIRST_RELIC { "Defeat the warden first".into() } else { "Buy at a town shop first".into() }
        } else if kit == set.installed {
            "Currently fitted".into()
        } else if set.has(kit) {
            "Fit kit    /    Free".into()
        } else {
            format!("Craft and fit    /    {scrap} scrap{}", if hides > 0 { "    1 hide" } else { "" })
        };
        self.command(
            c,
            v(1081., 751.),
            439.,
            "E",
            &word,
            Action::Fit,
            rank > 0 && kit != set.installed && (set.has(kit) || run.scrap >= scrap && run.hides >= hides),
        );
        c.edge(79., 709., 891., alpha(FAINT, 0.71));
        for (i, (label, value, old, suffix, precision, sign)) in [
            ("DAMAGE", gun.damage, base.damage, if gun.pellets == 1 { "" } else { " / pellet" }, 0, 1.),
            ("FIRE RATE", 60. / gun.delay, 60. / base.delay, " rpm", 0, 1.),
            ("RELOAD", gun.load, base.load, " s", 2, -1.),
            ("RECOIL", gun.kick * 1000., base.kick * 1000., " mrad", 1, -1.),
            ("ZOOM", gun.zoom, base.zoom, " x", 2, 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 80. + i as f32 * 182.;
            let delta = (value - old) * sign;
            c.label(x, 742., label, 15., GREY);
            c.bold(
                x,
                782.,
                &format!("{value:.precision$}{suffix}"),
                24.,
                if delta > 0. {
                    TEAL
                } else if delta < 0. {
                    RED
                } else {
                    IVORY
                },
            );
        }
        c.key(76., 866., "ESC", IVORY);
        c.bold(138., 866., "Arsenal", 20., SILVER);
        self.button(v(66., 842.), v(227., 49.), Action::Back);
        for (x, key, text, n) in [(388., "Q", "Previous", -1), (560., "R", "Next", 1)] {
            c.key(x, 866., key, GOLD);
            c.text(x + 38., 866., text, 19., SILVER);
            self.button(v(x - 6., 841.), v(152., 49.), Action::NextGun(n));
        }
        c.right(
            1516.,
            866.,
            "Drag or A / D   Rotate      Right click   Reset      W / S   Preview kit",
            18.,
            SILVER,
        );
    }
}

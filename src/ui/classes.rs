use super::*;
use crate::controls::{Bind, Bindings};

pub(super) fn insignia(class: Class) -> Glyph {
    match class {
        Class::Soldier => Glyph::Shield,
        Class::Marksman => Glyph::Eye,
        Class::Engineer => Glyph::Bolt,
    }
}

pub(super) fn extra_hp(n: f32) -> String {
    if n.fract() == 0. { format!("+{n:.0}") } else { format!("+{n:.1}") }
}

pub(super) fn class_key(input: &Commands) -> Option<usize> {
    [Key::Digit1, Key::Digit2, Key::Digit3].into_iter().position(|k| input.key(k))
}

impl Ui {
    pub(super) fn new_hunter(&self) -> bool {
        self.campaigns.slots.iter().all(crate::save::Slot::empty)
    }
    fn class_list(&mut self, c: &mut Canvas) {
        let start = -c.origin;
        c.fade(start, v(c.screen.x, c.origin.y + 215.), INK, alpha(INK, 0.), false);
        c.fade(v(start.x, 445.), v(c.screen.x, 167.), alpha(INK, 0.), alpha(INK, 0.97), false);
        c.rect(start.x, 612., c.screen.x, c.origin.y + 288., alpha(INK, 0.97));
        c.crest(v(105., 80.), 36., GOLD);
        c.label(166., 79., &format!("SLOT 0{}", self.restart.destination + 1), 18., GOLD);
        c.title(800., 77., "Choose your class", 46., IVORY);
        c.right(1512., 80., "THE LAST WATCH", 18., GOLD);
        c.edge(68., 127., 1464., FAINT);
        for (i, class) in CLASSES.into_iter().enumerate() {
            let x = 312. + i as f32 * 488.;
            let act = Action::PreviewClass(i);
            let lit = self.hovered == Some(act);
            let col = if lit { GOLD } else { IVORY };
            let (role, skill, sidearm) = match class {
                Class::Soldier => (
                    "Front line   /   All weapons",
                    "Rally to reload and resist damage.",
                    "Mercy pistol   /   Rapid fire",
                ),
                Class::Marksman => (
                    "Long range   /   Sniper",
                    "Mark enemies and pierce shields.",
                    "Vesper pistol   /   2.4x optic",
                ),
                Class::Engineer => (
                    "Area control   /   Explosives",
                    "Deploy a sentry to cover your flank.",
                    "Rivet pistol   /   Quick reload",
                ),
            };
            if i != 0 {
                c.rect(x - 244., 180., 1., 560., alpha(FAINT, 0.7));
            }
            if lit {
                c.fade(v(x - 227., 465.), v(454., 300.), alpha(WINE, 0.), alpha(WINE, 0.38), false);
                c.edge(x - 226., 763., 452., GOLD);
            }
            c.rhombus(v(x, 556.), 30., 1.5, GOLD);
            c.icon(insignia(class), v(x, 556.), 16., GOLD);
            c.title(x, 619., class.name(), 37., col);
            c.center(x, 669., role, 23., GOLD);
            c.center(x, 707., skill, 22., SILVER);
            c.center(x, 741., sidearm, 19., TEAL);
            c.key(x - 13., 162., &(i + 1).to_string(), col);
            self.button(v(x - 235., 138.), v(470., 635.), act);
        }
        c.center(
            800.,
            800.,
            "Select a class to review its perks. Your choice is permanent once you begin.",
            23.,
            IVORY,
        );
        c.edge(68., 836., 1464., FAINT);
        c.key(79., 866., "Esc", IVORY);
        c.bold(143., 866., "Back", 20., SILVER);
        self.button(v(69., 837.), v(310., 58.), Action::Back);
        c.right(1514., 866., "1 / 2 / 3    Choose class", 19., SILVER);
    }
    fn hunter_stats(&self, c: &mut Canvas, run: &Run) {
        c.label(83., 168., "YOUR HUNTER", 17., GOLD);
        c.icon(insignia(run.class()), v(106., 232.), 22., GOLD);
        c.heading(155., 232., run.class().name(), 32., IVORY);
        c.edge(83., 279., 391., FAINT);
        for (i, (label, value)) in [
            ("Level", run.level().to_string()),
            ("Max health", format!("{:.0}", run.max_hp())),
            ("Weapon", format!("{}   LV {}", run.gun().name, run.gun_levels[run.weapon()])),
            ("Damage", format!("{:.1}", run.gun().damage)),
            ("Armour", run.suit().name.to_owned()),
            ("Protection", format!("{:.1}%", run.suit().reduction)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 309. + i as f32 * 40.;
            c.text(83., y, label, 21., SILVER);
            c.right(474., y, &value, 21., IVORY);
        }
        c.edge(83., 540., 391., FAINT);
    }

    pub(super) fn portrait_frame(&self, c: &mut Canvas, run: &Run, title: &str, section: &str) {
        let start = -c.origin;
        let left = -start.x + 527.;
        let right = c.screen.x - c.origin.x - 1073.;
        c.rect(start.x, start.y, left - 89., c.screen.y, alpha(INK, 0.94));
        c.fade(v(438., start.y), v(242., c.screen.y), alpha(INK, 0.94), alpha(INK, 0.), true);
        c.fade(v(920., start.y), v(214., c.screen.y), alpha(INK, 0.), alpha(INK, 0.94), true);
        c.rect(1134., start.y, right - 61., c.screen.y, alpha(INK, 0.94));
        c.fade(start, v(c.screen.x, c.origin.y + 217.), INK, alpha(INK, 0.), false);
        c.fade(v(start.x, 641.), v(c.screen.x, c.origin.y + 259.), alpha(INK, 0.), INK, false);
        c.crest(v(102., 76.), 34., GOLD);
        c.heading(162., 78., title, 42., IVORY);
        c.center_label(800., 76., section, 19., GOLD);
        c.right(1512., 76., &format!("Level {}     /     {} XP", run.level(), run.xp), 22., IVORY);
        c.edge(68., 120., 1464., FAINT);
    }
    pub(super) fn classes(&mut self, c: &mut Canvas, w: &World, g: &Game, bind: &Bindings) {
        let preview;
        let run = if self.page == Classes {
            let Some(class) = self.restart.class else {
                self.class_list(c);
                return;
            };
            preview = Run::stationed(w, class);
            &preview
        } else {
            &g.run
        };
        let level = run.level();
        let class = run.class();
        if self.page == Progression {
            self.portrait_frame(c, run, "Progression", "THE LAST WATCH");
            self.hunter_stats(c, run);
        } else {
            self.portrait_frame(c, run, "New campaign", &format!("SLOT 0{}", self.restart.destination + 1));
            c.label(83., 168., "CHOOSE A CLASS", 17., GOLD);
            for (i, k) in CLASSES.into_iter().enumerate() {
                let y = 205. + i as f32 * 117.;
                let action = Action::PreviewClass(i);
                let sel = k == class;
                let col = if sel {
                    IVORY
                } else if self.hovered == Some(action) {
                    GOLD
                } else {
                    SILVER
                };
                if sel {
                    c.fade(v(65., y), v(432., 108.), alpha(WINE, 0.73), alpha(WINE, 0.02), true);
                    c.rect(65., y, 3., 108., GOLD);
                }
                c.rhombus(v(116., y + 53.), 32., 1.5, if sel { GOLD } else { FAINT });
                c.icon(insignia(k), v(116., y + 53.), 17., if sel { GOLD } else { col });
                c.heading(170., y + 37., k.name(), 28., col);
                let caption = match k {
                    Class::Soldier => "All weapons   /   Front line",
                    Class::Marksman => "Sniper   /   Long range",
                    Class::Engineer => "Explosives   /   Turrets",
                };
                c.text(171., y + 75., caption, 20., if sel { IVORY } else { GREY });
                c.key(431., y + 37., &(i + 1).to_string(), if sel { GOLD } else { GREY });
                self.button(v(65., y), v(429., 108.), action);
                c.edge(76., y + 108., 401., alpha(FAINT, 0.63));
            }
        }
        if self.page == Classes {
            let sidearm = run.gun();
            c.label(83., 591., "STARTING PISTOL    /    LV 1", 16., GOLD);
            super::menus::silhouette(c, v(131., 650.), 0.72, sidearm.style, IVORY);
            c.heading(199., 644., sidearm.name, 33., IVORY);
            c.text(
                83.,
                704.,
                &format!(
                    "{:.0} damage   /   {:.0} rpm   /   {:.2}s reload",
                    sidearm.damage,
                    60. / sidearm.delay,
                    sidearm.load
                ),
                21.,
                SILVER,
            );
            c.wrapped(
                83.,
                753.,
                "Unlimited spares. Loot the dead or buy new guns in free towns.",
                21.,
                393.,
                TEAL,
            );
        } else {
            c.label(83., 591., "TRAINING    /    NEXT LEVEL", 16., GOLD);
            let growth = run.growth();
            let next = Growth::at(level + 1);
            for (j, (name, now, then)) in [
                (
                    "Gunnery",
                    format!("+{:.1}%", (growth.gunnery - 1.) * 100.),
                    format!("+{:.1}%", (next.gunnery - 1.) * 100.),
                ),
                ("Armour health", extra_hp(growth.health), extra_hp(next.health)),
                (
                    "Extra protection",
                    format!("{:.1}%", growth.protection * 100.),
                    format!("{:.1}%", next.protection * 100.),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 646. + j as f32 * 43.;
                c.text(83., y, name, 21., SILVER);
                c.right(344., y, &now, 21., IVORY);
                c.center(369., y, ">", 20., GREY);
                c.right(475., y, &then, 21., TEAL);
            }
            c.text(
                83.,
                782.,
                &format!("{} XP to level {}", XP_PER_LEVEL - run.xp % XP_PER_LEVEL, level + 1),
                20.,
                GOLD,
            );
            c.rect(83., 803., 391., 4., FAINT);
            c.rect(83., 803., 391. * run.progress(), 4., GOLD);
        }
        let x = 1101.;
        c.label(x, 168., "SPECIALTY", 17., GOLD);
        c.wrapped(x, 216., class.specialty(), 24., 414., IVORY);
        c.edge(x, 279., 410., FAINT);
        let width = c.key(x, 331., bind.name(Bind::Ability), TEAL);
        c.heading(x + width + 17., 330., class.ability(), 31., IVORY);
        c.wrapped(x, 391., class.effect(), 22., 418., SILVER);
        c.bold(
            x,
            500.,
            &format!("{:.0}s active     /     {:.0}s cooldown", class.duration(level), class.cooldown(level)),
            21.,
            TEAL,
        );
        c.edge(x, 540., 410., FAINT);
        c.label(x, 581., "CLASS PERKS", 17., GOLD);
        for (i, (lv, line)) in MILESTONES.into_iter().zip(class.perks()).enumerate() {
            let y = 631. + i as f32 * 49.;
            let unlocked = level >= lv;
            let col = if unlocked { TEAL } else { GREY };
            if unlocked {
                c.diamond(v(x + 8., y), 6., col);
            } else {
                c.icon(Glyph::Lock, v(x + 8., y), 9., col);
            }
            c.bold(x + 30., y, &format!("{lv:02}"), 20., col);
            c.text(x + 75., y, line, 20., if unlocked { IVORY } else { SILVER });
        }
        c.title(800., 186., class.name(), 42., IVORY);
        if self.page == Classes {
            let replacing = !self.campaigns.slots[self.restart.destination].empty();
            let label =
                if replacing { "Review replacement".to_owned() } else { format!("Begin as {}", class.name()) };
            self.command(c, v(621., 737.), 358., "Enter", &label, Action::ChooseClass, true);
            c.center(800., 805., "Your class is permanent.", 22., GOLD);
        } else {
            c.icon(Glyph::Lock, v(800., 744.), 15., GOLD);
            c.center(800., 785., "Class locked for this campaign", 22., GOLD);
        }
        c.edge(68., 836., 1464., FAINT);
        c.key(79., 866., "Esc", IVORY);
        c.bold(143., 866., if self.in_game { "Skills" } else { "Back" }, 20., SILVER);
        self.button(v(69., 837.), v(310., 58.), Action::Back);
        if self.page == Classes {
            self.command(c, v(1294., 844.), 220., "Tab", "All classes", Action::ClassList, true);
        } else {
            c.right(
                1514.,
                866.,
                "To choose another class, start a new campaign in a different slot.",
                19.,
                SILVER,
            );
        }
    }
}

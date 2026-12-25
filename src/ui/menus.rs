use super::*;
impl Ui {
    pub(super) fn rows(&mut self, c: &mut Canvas, labels: &[&str], x: f32, y: f32, step: f32) {
        for (i, &name) in labels.iter().enumerate() {
            let h = y + i as f32 * step;
            let selected = i == self.selected;
            self.button(v(x - 26., h - step * 0.49), v(460., step * 0.98), Action::Choice(i));
            let color = if selected { IVORY } else { SILVER };
            if selected {
                c.fade(
                    v(x - 28., h - step * 0.45),
                    v(445., step * 0.9),
                    alpha(WINE, 0.61),
                    alpha(WINE, 0.),
                    true,
                );
                c.rect(x - 28., h - step * 0.45, 2.4, step * 0.9, RED);
                c.rhombus(v(x - 1., h), 8.1, 1.4, GOLD);
                c.diamond(v(x - 1., h), 3.5, IVORY);
            } else {
                c.diamond(v(x - 1., h), 3.5, FAINT);
            }
            c.print(v(x + 24., h), name, Face::Serif, if selected { 28. } else { 25. }, 1.28, color);
        }
    }
    pub(super) fn main_menu(&mut self, c: &mut Canvas, g: &Game) {
        let start = -c.origin;
        let extent = c.screen;
        c.fade(start, v(extent.x, extent.y * 0.25), alpha(INK, 0.67), alpha(INK, 0.), false);
        c.fade(
            start + v(0., extent.y * 0.58),
            v(extent.x, extent.y * 0.42),
            alpha(INK, 0.),
            alpha(INK, 0.94),
            false,
        );
        c.fade(start, v(1050. + c.origin.x, extent.y), INK, alpha(INK, 0.), true);
        c.fade(start, v(834. + c.origin.x, extent.y), alpha(INK, 0.84), alpha(INK, 0.), true);
        if self.page == Title {
            c.rect(start.x, start.y, c.origin.x + 501., extent.y, alpha(INK, 0.91));
            c.fade(v(501., start.y), v(352., extent.y), alpha(INK, 0.91), alpha(INK, 0.), true);
        }
        let title = self.page == Title;
        if title {
            let center = 433.;
            c.crest(v(center, 141.), 55., GOLD);
            for s in [-1., 1.] {
                let p = v(center + s * 78., 141.);
                c.fade(
                    if s < 0. { p - v(172., 0.) } else { p },
                    v(172., 1.2),
                    if s < 0. { alpha(GOLD, 0.) } else { GOLD },
                    if s < 0. { GOLD } else { alpha(GOLD, 0.) },
                    true,
                );
                c.diamond(p, 3.6, GOLD);
            }
            let word = "DARKPOLE";
            let size = 106.;
            let w = c.width(word, Face::Display, size, 3.);
            c.print(v(center - w * 0.5 + 3., 264.), word, Face::Display, size, 3., alpha(INK, 0.93));
            c.print(v(center - w * 0.5, 260.), word, Face::Display, size, 3., IVORY);
            let small = "THE HOLLOW KING";
            let w = c.width(small, Face::Bold, 19., 7.);
            c.print(v(center - w * 0.5, 342.), small, Face::Bold, 19., 7., GOLD);
            c.edge(center - w * 0.5 - 121., 342., 99., FAINT);
            c.edge(center + w * 0.5 + 22., 342., 99., FAINT);
            let saved = self.campaigns.current().is_some();
            let rows: &[&str] = if saved && self.plus_source().is_some() {
                &["Continue", "Campaigns / +", "Field guide", "Settings", "Quit"]
            } else if saved {
                &["Continue", "Campaigns", "Field guide", "Settings", "Quit"]
            } else if self.campaigns.slots.iter().any(|s| s.damaged) {
                &["Campaigns", "Field guide", "Settings", "Quit"]
            } else {
                &["New campaign", "Field guide", "Settings", "Quit"]
            };
            self.rows(c, rows, 143., 459., 62.);
            if self.new_hunter() {
                for (i, class) in CLASSES.into_iter().enumerate() {
                    self.command(
                        c,
                        v(116. + i as f32 * 178., 698.),
                        166.,
                        &(i + 1).to_string(),
                        class.name(),
                        Action::PreviewClass(i),
                        true,
                    );
                }
            }
            if saved {
                c.label(
                    116.,
                    789.,
                    &format!(
                        "{}    /    LEVEL {}    /    {} OF {TOWNS} TOWNS    /    {} OF 4 SEALS",
                        g.run.class().name().to_uppercase(),
                        g.run.level(),
                        g.run.towns(),
                        g.run.seals()
                    ),
                    16.,
                    SILVER,
                );
                c.text(
                    116.,
                    827.,
                    &format!(
                        "Slot {}     /     {}     /     {} min{}",
                        self.campaigns.active + 1,
                        g.run.location_name(),
                        g.run.seconds as u32 / 60,
                        if self.campaigns.slots[self.campaigns.active].damaged {
                            "     /     Backup"
                        } else {
                            ""
                        }
                    ),
                    20.,
                    GREY,
                );
            } else {
                c.text(116., 778., "Santa raised the dead on the longest night.", 23., SILVER);
                c.text(116., 811., "One city of living elves still holds the line.", 23., SILVER);
            }
        } else {
            c.fill(alpha(INK, 0.49));
            let (tag, word, desc, rows): (&str, &str, String, &[&str]) = match self.page {
                Pause => (
                    "DARKPOLE     /     CAMPAIGN",
                    "Paused",
                    format!(
                        "{}    /    Level {}    /    Towns  {} of {TOWNS}    /    Seals  {} of 4",
                        g.run.class().name(),
                        g.run.level(),
                        g.run.towns(),
                        g.run.seals()
                    ),
                    &[
                        "Resume",
                        "World map",
                        "Arsenal",
                        "Field guide",
                        "Settings",
                        "Save and title",
                        "Save and quit",
                    ],
                ),
                Won => (
                    "THE HOLLOW KING HAS FALLEN",
                    "Dawn returns",
                    "For the first time in a century, the bells belong to the living.".into(),
                    &["Return to the Pole", "Title screen"],
                ),
                Dead if g.run.opening.convoy() => (
                    "THE SOUTH ROAD",
                    "You fell",
                    format!("{}     /     Return to the survivors. Defeated attackers stay down.", g.note),
                    &["Rejoin the convoy", "Title screen"],
                ),
                _ => (
                    "THE WINTER CLAIMS ANOTHER",
                    "You fell",
                    format!("{}     /     Your liberated towns and gear remain.", g.note),
                    &["Return to safety", "Title screen"],
                ),
            };
            c.crest(v(153., 126.), 39., if self.page == Dead { RED } else { GOLD });
            c.label(227., 127., tag, 17., GOLD);
            c.heading(113., 226., word, 71., IVORY);
            c.wrapped(117., 303., &desc, 22., 657., SILVER);
            if self.page == Won {
                c.wrapped(117.,388.,"The bells fall silent. At Last Hearth, Yrsa hangs her brother's bell on the western gate. Spring is a word the elves can say again.",24.,569.,IVORY);
                c.bold(117., 589., "New Game + unlocked at the title screen", 20., GOLD);
                c.label(
                    117.,
                    545.,
                    &format!(
                        "{} UNDEAD SLAIN    /    {} HUNTS    /    {:.1} KM",
                        g.run.stats.slain,
                        g.run.stats.harvested,
                        g.run.stats.metres / 1000.
                    ),
                    17.,
                    GOLD,
                );
            }
            self.rows(
                c,
                rows,
                146.,
                if self.page == Pause {
                    393.
                } else if self.page == Won {
                    656.
                } else {
                    452.
                },
                if self.page == Pause { 58. } else { 70. },
            );
        }
        let actions = if self.touch {
            "Tap a choice to continue"
        } else if cfg!(target_arch = "wasm32") {
            "W / S    Select       Enter    Confirm       F11    Fullscreen"
        } else {
            "W / S    Select       Enter    Confirm"
        };
        c.right(1528., 846., actions, 18., alpha(SILVER, 0.84));
    }
    pub(super) fn frame(&mut self, c: &mut Canvas, g: &Game) {
        c.fill(alpha(INK, 0.914));
        c.paper(-c.origin.x, -c.origin.y, c.screen.x, c.screen.y, alpha(DARK, 0.78));
        c.fade(-c.origin, v(c.screen.x, c.screen.y * 0.54), 0x2230398a, 0x10171c00, false);
        let title = match self.page {
            Campaigns => "Campaigns",
            Map => "Atlas",
            Skills => "Skills",
            Arsenal => "Arsenal",
            Journal => "Journal",
            Quests => "Town quests",
            Help => "Field guide",
            Settings if self.keys_open => "Controls",
            Settings => "Settings",
            Cook => "Cookfire",
            _ => "",
        };
        c.crest(v(99., 76.), 34., GOLD);
        c.heading(159., 78., title, 41., IVORY);
        if matches!(self.page, Map | Arsenal | Skills | Journal) {
            for (i, (page, name, key)) in [
                (Map, "MAP", "M"),
                (Arsenal, "ARSENAL", "I"),
                (Skills, "SKILLS", "K"),
                (Journal, "JOURNAL", "J"),
            ]
            .into_iter()
            .enumerate()
            {
                let p = v(473. + i as f32 * 180., 76.);
                let selected = page == self.page;
                let a = Action::Page(page);
                let color = if selected {
                    GOLD
                } else if self.hovered == Some(a) {
                    IVORY
                } else {
                    GREY
                };
                c.key(p.x, p.y, key, color);
                c.label(p.x + 39., p.y, name, 17., color);
                if selected {
                    c.rect(p.x, 118., 139., 3., GOLD);
                }
                self.button(p - v(8., 29.), v(166., 58.), a);
            }
            c.right(1506., 63., &format!("Level {}     /     {} XP", g.run.level(), g.run.xp), 21., IVORY);
            c.rect(1280., 91., 226., 4., 0x383f46ff);
            c.rect(1280., 91., 226. * g.run.progress(), 4., GOLD);
        } else {
            c.right(1512., 78., "D A R K P O L E     /     T H E   H O L L O W   K I N G", 17., GREY);
        }
        c.edge(68., 120., 1460., FAINT);
        c.edge(68., 836., 1460., alpha(FAINT, 0.69));
        let word =
            if matches!(self.page, Settings | Help | Campaigns | Quests) { "Back" } else { "Return to game" };
        c.key(75., 865., "ESC", IVORY);
        c.bold(136., 865., word, 19., SILVER);
        self.button(v(70., 841.), v(248., 47.), Action::Back);
    }
    #[expect(clippy::too_many_arguments, reason = "Shared menu control combines layout, label, key and action")]
    pub(super) fn command(
        &mut self,
        c: &mut Canvas,
        p: Vec2,
        width: f32,
        key: &str,
        word: &str,
        action: Action,
        enabled: bool,
    ) {
        let color = if enabled { IVORY } else { GREY };
        let selected = self.hovered == Some(action) && enabled;
        c.rect(p.x, p.y, width, 45., if selected { alpha(WINE, 0.76) } else { 0x171e23ff });
        c.outline(p.x, p.y, width, 45., if selected { GOLD } else { FAINT });
        let w = c.key(p.x + 13., p.y + 22.5, key, color);
        c.bold(p.x + 27. + w, p.y + 22.5, word, 21., color);
        self.button(p, v(width, 45.), action);
    }
    pub(super) fn settings(&mut self, c: &mut Canvas, s: &Settings) {
        let format_percent = |a: f32| format!("{:.0}%", a * 100.);
        let yes = |b| if b { "On".to_string() } else { "Off".to_string() };
        let values = [
            ["Pilgrim", "Hunter", "Nightmare"][s.difficulty].to_owned(),
            format!("{:.1}", s.sensitivity),
            yes(s.invert),
            format!("{:.0} degrees", s.fov),
            format_percent(s.shake),
            format_percent(s.volume),
            format_percent(s.music),
            format_percent(s.brightness),
            ["Low", "Medium", "High"][s.detail].to_owned(),
            yes(s.fullscreen),
            yes(s.hints),
            yes(s.show_fps),
            format!("{}%", s.render_scale),
        ];
        let names = [
            "Difficulty",
            "Mouse sensitivity",
            "Invert vertical look",
            "Vertical field of view",
            "Camera shake",
            "Master volume",
            "Music volume",
            "Brightness",
            "World detail",
            "Fullscreen",
            "Travel hints",
            "Frame rate",
            "Render scale",
        ];
        let help = [
            "Adjust incoming damage. Pilgrim is forgiving. Hunter is the standard campaign. Nightmare demands cover and preparation.",
            "Higher values turn the camera faster. Fine aim slows automatically as you zoom.",
            "Reverse up and down while looking with the mouse.",
            "A wider angle shows more of the landscape. A narrower one makes distant targets larger.",
            "Control camera movement from impacts and explosions.",
            "Adjust all sound, including the wind and weapon effects.",
            "Adjust the score independently of sound effects.",
            "Keep the trails visible in deep shadow. The default is 100%.",
            "Reduce the distance at which fine model details appear. Low also disables contact shading.",
            "Toggle borderless fullscreen with F11.",
            "Show key reminders during the first journey.",
            "Toggle the frame counter with F3.",
            "Lower the resolution of the 3D scene to improve performance. Text and menus stay at the window resolution.",
        ];
        for i in 0..names.len() {
            let y = 171. + i as f32 * 51.2;
            let sel = i == self.selected;
            let col = if sel { IVORY } else { SILVER };
            if sel {
                c.fade(v(162., y - 24.), v(786., 49.), alpha(WINE, 0.69), alpha(WINE, 0.09), true);
            }
            c.bold(185., y, names[i], 23., col);
            c.center(781., y, &values[i], 23., if sel { GOLD } else { SILVER });
            c.edge(166., y + 25., 796., alpha(FAINT, 0.43));
            self.button(v(161., y - 24.), v(795., 48.), Action::Choice(i));
            for s in [-1., 1.] {
                let x = 781. + s * 148.;
                let a = Action::Option(i, s as i32);
                c.center(
                    x,
                    y,
                    if s < 0. { "<" } else { ">" },
                    27.,
                    if self.hovered == Some(a) { GOLD } else { col },
                );
                self.button(v(x - 22., y - 24.), v(45., 48.), a);
            }
        }
        c.label(1067., 207., "PREFERENCES", 17., GOLD);
        c.heading(1067., 267., names[self.selected], 25., IVORY);
        c.wrapped(1067., 323., help[self.selected], 22., 373., SILVER);
        self.command(c, v(1067., 498.), 381., "TAB", "Controls", Action::Keymap, true);
        c.wrapped(
            1067.,
            598.,
            "Use the arrows or click to adjust. Changes are applied immediately.",
            21.,
            391.,
            GREY,
        );
        self.command(c, v(1067., 728.), 381., "R", "Restore defaults", Action::Reset, true);
    }
    pub(super) fn arsenal(&mut self, c: &mut Canvas, g: &Game) {
        let run = &g.run;
        c.label(79., 164., "FIELD LOADOUT", 17., GOLD);
        self.command(
            c,
            v(346., 142.),
            316.,
            "R",
            &format!("Armour    /    {}", run.suit().name),
            Action::Page(Outfit),
            true,
        );
        self.command(c, v(675., 142.), 291., "F", "Mark nearest shop", Action::FindShop(None), true);
        c.right(1519., 165., &format!("{} scrap     /     {} hides", run.scrap, run.hides), 22., GOLD);
        for i in 0..4 {
            let p = v(78. + i as f32 * 226., 201.);
            let col = if self.equipped == i { GOLD } else { SILVER };
            c.rect(p.x, p.y, 211., 54., if self.equipped == i { alpha(WINE, 0.53) } else { 0x1c2228ff });
            c.key(p.x + 13., p.y + 27., &format!("{}", i + 1), col);
            c.bold(p.x + 51., p.y + 27., run.slot_name(i), 20., col);
            c.outline(p.x, p.y, 211., 54., alpha(col, 0.57));
            self.button(p, v(211., 54.), Action::Slot(i));
        }
        for (i, &rank) in run.ranks.iter().enumerate() {
            let gun = run.issued(i);
            let x = 78. + (i % 2) as f32 * 452.;
            let y = 276. + (i / 2) as f32 * 77.;
            let sel = self.selected == i;
            let available = rank > 0;
            let color = if sel {
                IVORY
            } else if available {
                SILVER
            } else {
                GREY
            };
            self.button(v(x, y), v(436., 70.), Action::Choice(i));
            if sel {
                c.fade(v(x, y), v(436., 70.), alpha(WINE, 0.68), alpha(WINE, 0.09), true);
                c.rect(x, y, 2.4, 70., GOLD);
            }
            c.edge(x, y + 70., 431., alpha(FAINT, 0.48));
            silhouette(c, v(x + 78., y + 32.), 0.57, gun.style, color);
            c.bold(x + 157., y + 21., gun.name, 22., color);
            c.text(x + 157., y + 49., gun.class, 18., if sel { SILVER } else { GREY });
            if available {
                let level = run.gun_levels[i];
                let stale = run.stock_level().saturating_sub(level) >= DANGEROUS_GAP as u8;
                c.right(x + 412., y + 21., &format!("LV {level}"), 18., if stale { RED } else { TEAL });
                for n in 0..rank {
                    c.diamond(v(x + 408. - n as f32 * 11., y + 49.), 4.5, GOLD);
                }
            } else if i >= FIRST_RELIC {
                c.icon(Glyph::Skull, v(x + 394., y + 34.), 13., RED);
            } else if run.offer(i).locked {
                c.right(x + 411., y + 35., &format!("LV {}", STOCK_LEVEL[i]), 18., GREY);
            } else {
                c.icon(Glyph::Coin, v(x + 348., y + 36.), 10., GOLD);
                c.right(x + 411., y + 36., &run.offer(i).price.to_string(), 20., GOLD);
            }
        }
        let i = self.selected;
        let gun = run.configured(i);
        let x = 1041.;
        let rank = run.ranks[i];
        c.heading(x, 221., gun.name, 36., IVORY);
        if i >= FIRST_RELIC {
            c.icon(Glyph::Bolt, v(x + 411., 233.), 18., GOLD);
        }
        let level_tag = if rank == 0 { "PREVIEW LV" } else { "LV" };
        c.label(
            x,
            261.,
            &format!("{}   /   {level_tag} {}", gun.class.to_uppercase(), run.preview_level(i)),
            16.,
            GOLD,
        );
        c.wrapped(x, 300., gun.text, 20., 444., SILVER);
        let labels = ["Damage", "Rate of fire", "Magazine", "Reload"];
        let stats = [
            format!(
                "{:.0}{}",
                run.damage(i),
                if gun.pellets > 1 { format!(" x {}", gun.pellets) } else { String::new() }
            ),
            format!("{:.0} rpm", 60. / gun.delay),
            format!("{} rounds", gun.mag),
            format!("{:.1} sec", gun.load),
        ];
        for n in 0..4 {
            let y = 445. + n as f32 * 40.;
            c.text(x, y, labels[n], 21., SILVER);
            c.right(x + 449., y, &stats[n], 21., IVORY);
            c.edge(x, y + 19., 449., alpha(FAINT, 0.57));
        }
        let fit = if gun.kit == Kit::Standard {
            "Inspect and customise".to_string()
        } else {
            format!("Gunsmith    /    {}", gun.kit.name())
        };
        self.command(c, v(x, 371.), 448., "TAB", &fit, Action::Inspect, true);
        if rank == 0 && i >= FIRST_RELIC {
            c.icon(Glyph::Lock, v(x + 20., 660.), 17., RED);
            c.wrapped(
                x + 54.,
                657.,
                &format!(
                    "Defeat {} in {} to claim this weapon.",
                    WARDENS[i - FIRST_RELIC],
                    REGIONS[i - FIRST_RELIC]
                ),
                22.,
                384.,
                SILVER,
            );
        } else if rank == 0 {
            c.icon(Glyph::Shop, v(x + 18., 638.), 16., GOLD);
            c.label(x + 51., 639., "ENEMY LOOT OR TOWN SHOP", 16., GOLD);
            let offer = run.offer(i);
            let text = if offer.locked {
                format!(
                    "Loot in tougher districts or reach level {} to buy this gun in a free town.",
                    offer.level
                )
            } else {
                format!(
                    "Look for gold markers on the battlefield or pay {} scrap at a town counter.",
                    offer.price
                )
            };
            c.wrapped(x, 686., &text, 22., 442., SILVER);
        } else {
            let text = format!("Equip in slot {}", self.equipped + 1);
            self.command(c, v(x, 621.), 448., "E", &text, Action::Choice(i), true);
            if rank > 0 && rank < 3 {
                let (cost, hides) = run.upgrade_price(i);
                self.command(
                    c,
                    v(x, 687.),
                    448.,
                    "U",
                    &format!(
                        "Rank up    /    {cost} scrap    {hides} hide{}",
                        if hides == 1 { "" } else { "s" }
                    ),
                    Action::Upgrade,
                    run.scrap >= cost && run.hides >= hides,
                );
                c.text(x, 753., "Each rank adds 18% base damage.", 19., GREY);
            } else if rank == 3 {
                c.label(x, 719., "MAXIMUM RANK", 17., TEAL);
            }
            if i < FIRST_RELIC && run.offer(i).replacement {
                let offer = run.offer(i);
                c.text(
                    x,
                    793.,
                    &format!("Town upgrade    /    LV {} for {} scrap", offer.level, offer.price),
                    19.,
                    TEAL,
                );
            }
        }
        c.right(
            1512.,
            867.,
            if self.touch {
                "Tap a slot, then tap an owned weapon to equip it"
            } else {
                "1 – 4   Select slot      /      Enter   Equip      /      U   Improve"
            },
            18.,
            SILVER,
        );
    }
    pub(super) fn skills(&mut self, c: &mut Canvas, g: &Game) {
        self.command(
            c,
            v(583., 142.),
            440.,
            "TAB",
            &format!("{}    /    Class progression", g.run.class().name()),
            Action::Page(Progression),
            true,
        );
        let points = g.run.points();
        let noun = if points == 1 { "POINT" } else { "POINTS" };
        c.label(87., 169., &format!("{points} SKILL {noun} AVAILABLE"), 17., GOLD);
        c.right(
            1508.,
            169.,
            &format!("{} XP until next level", XP_PER_LEVEL - g.run.xp % XP_PER_LEVEL),
            21.,
            SILVER,
        );
        for r in 0..3 {
            let x = 86. + r as f32 * 487.;
            c.icon([Glyph::Knife, Glyph::Shield, Glyph::Horn][r], v(x + 29., 234.), 22., GOLD);
            c.heading(x + 79., 234., BRANCHES[r], 30., IVORY);
            c.edge(x, 275., 445., FAINT);
            for j in 0..5 {
                let id = r * 5 + j;
                let y = 327. + j as f32 * 104.;
                let skill = &TALENTS[id];
                let owned = g.run.skills[id];
                let sel = id == self.selected;
                let can = g.run.can_learn(id);
                let color = if owned {
                    TEAL
                } else if can {
                    GOLD
                } else {
                    GREY
                };
                self.button(v(x - 5., y - 42.), v(459., 96.), Action::Choice(id));
                if sel {
                    c.fade(v(x - 5., y - 42.), v(459., 96.), alpha(WINE, 0.53), alpha(WINE, 0.), true);
                }
                if j > 0 {
                    c.line(v(x + 29., y - 77.), v(x + 29., y - 24.), 1.5, alpha(color, 0.68));
                }
                let p = v(x + 29., y);
                c.rhombus(p, 23., 1.5, color);
                if owned {
                    c.icon(Glyph::Star, p, 15., TEAL);
                } else if can {
                    c.diamond(p, 7., GOLD);
                } else {
                    c.icon(Glyph::Lock, p, 13., GREY);
                }
                c.bold(
                    x + 79.,
                    y - 17.,
                    skill.name,
                    24.,
                    if owned {
                        TEAL
                    } else if sel || can {
                        IVORY
                    } else {
                        SILVER
                    },
                );
                c.wrapped(x + 79., y + 14., skill.text, 19., 355., if sel || owned { SILVER } else { GREY });
            }
        }
        c.right(
            1508.,
            866.,
            "Earn skill points for 15 levels    /    Find or buy higher-level guns",
            18.,
            SILVER,
        );
    }
    pub(super) fn journal(&mut self, c: &mut Canvas, w: &World, g: &Game, b: &crate::controls::Bindings) {
        let stats = &g.run.stats;
        if g.run.on_orders() {
            c.label(91., 177., "LAST HEARTH     /     FIRST ORDERS", 17., GOLD);
            c.heading(91., 237., g.run.opening.title(), 34., IVORY);
            let now = g.run.opening.order();
            for (index, title) in ORDERS.iter().enumerate() {
                let y = 289. + index as f32 * 39.;
                let (status, tint) = if index < now {
                    ("Complete", TEAL)
                } else if index == now {
                    ("In progress", GOLD)
                } else {
                    ("Pending", GREY)
                };
                c.icon(
                    if index == now {
                        Glyph::Quill
                    } else if index < now {
                        Glyph::Star
                    } else {
                        Glyph::Lock
                    },
                    v(106., y),
                    11.,
                    tint,
                );
                c.bold(137., y, title, 22., if index == now { IVORY } else { tint });
                c.right(657., y, status, 20., tint);
            }
        } else {
            c.label(91., 177., "THE LONGEST NIGHT", 17., GOLD);
            c.heading(
                91.,
                237.,
                if g.run.free[CITADEL] { "A new dawn" } else { "Break the four seals" },
                34.,
                IVORY,
            );
            if g.run.free[CITADEL] {
                c.wrapped(91.,300.,"The heart of the lich has shattered. Living elves keep the roads. Search the halls for lost letters, free the remaining prisoners and hunt under the sun.",23.,587.,SILVER);
                c.wrapped(91.,397.,"Choose Campaigns at the title screen. Start New Game + in an empty slot to keep this world and carry over class, XP, gear and skills.",22.,586.,SILVER);
            } else {
                c.wrapped(91.,300.,"Santa returned as a lich and bound the elves of the North Pole to twelve soul bells. His four wardens guard the road to the Crown of Midnight.",23.,587.,SILVER);
                c.wrapped(91.,397.,"Cut each alarm before the horn sounds. Kill the garrison, then sever the bell at the centre. Three freed towns expose a warden.",22.,586.,SILVER);
            }
        }
        let label = if g.run.on_orders() {
            format!("Track    /    {}", g.run.order_goal())
        } else if g.run.driving_from(w, HOME) {
            "Mark Last Hearth motor pool".to_string()
        } else if g.run.cold_start.complete() {
            "Mark Last Hearth snowmobile".to_string()
        } else {
            format!("Cold Start    /    {}", g.run.cold_start.goal())
        };
        self.command(c, v(91., 494.), 570., "B", &label, Action::FindSnowmobile(HOME), true);
        c.edge(91., 554., 570., FAINT);
        c.label(91., 594., "FIELD RECORD", 16., GOLD);
        for (j, (name, value)) in [
            ("Undead slain", stats.slain.to_string()),
            ("Headshots", stats.headshots.to_string()),
            ("Distance", format!("{:.1} km", stats.metres / 1000.)),
            ("Chests opened", stats.caches.to_string()),
            ("Deaths", stats.deaths.to_string()),
            ("Time", format!("{} min", g.run.seconds as u32 / 60)),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 91. + (j % 2) as f32 * 317.;
            let y = 647. + (j / 2) as f32 * 57.;
            c.text(x, y, name, 21., SILVER);
            c.right(x + 246., y, &value, 22., IVORY);
        }
        c.icon(Glyph::Ranger, v(106., 812.), 13., TEAL);
        c.bold(134., 812., &format!("{} / {TOWNS} scouts rescued", g.run.rescued(w)), 19., TEAL);
        c.right(
            657.,
            812.,
            &b.explain(if g.run.scout.is_none() {
                "{scout}    /    Mark nearest captive"
            } else {
                "{scout}    /    Call or dismiss scout"
            }),
            18.,
            SILVER,
        );
        c.label(785., 177., "LAST HEARTH     /     CONTRACTS", 17., GOLD);
        for (i, contract) in CONTRACTS.iter().enumerate() {
            let y = 242. + i as f32 * 101.;
            let n = g.run.task_progress()[i].min(contract.target);
            let done = g.run.contracts[i];
            let color = if done { TEAL } else { GOLD };
            c.icon(
                [Glyph::Horn, Glyph::Knife, Glyph::Star, Glyph::Alarm, Glyph::Camp, Glyph::Herb][i],
                v(806., y + 13.),
                18.,
                color,
            );
            c.bold(854., y, contract.title, 24., if done { TEAL } else { IVORY });
            c.text(854., y + 35., contract.task, 21., SILVER);
            let reward = format!("{} scrap", contract.reward);
            c.right(1496., y, if done { "Complete" } else { &reward }, 20., color);
            c.right(1496., y + 35., &format!("{n} / {}", contract.target), 20., SILVER);
            c.edge(786., y + 71., 711., alpha(FAINT, 0.56));
        }
        let n = w.letters.iter().filter(|i| g.run.used.contains(i)).count();
        self.command(
            c,
            v(358., 843.),
            333.,
            "Tab",
            &format!("Letters    /    {n} of {TOWNS}"),
            Action::Archive,
            true,
        );
        self.command(c, v(713., 843.), 320., "H", "The Old Hunt", Action::Page(Hunts), true);
        self.command(
            c,
            v(1057., 843.),
            451.,
            "Q",
            &format!("Town quests    /    {} of {}", g.run.quest_count(), TOWNS * CHAPTER),
            Action::Page(Quests),
            true,
        );
    }
    pub(super) fn cook(&mut self, c: &mut Canvas, g: &Game) {
        c.label(177., 203., "THE KETTLE", 17., GOLD);
        c.right(
            1429.,
            203.,
            &format!("{} meat     /     {} redwort     /     {} medkits", g.run.meat, g.run.herbs, g.run.kits),
            22.,
            IVORY,
        );
        for (i, recipe) in RECIPES.iter().enumerate() {
            let y = 283. + i as f32 * 98.;
            let sel = i == self.selected;
            let can = g.run.can_cook(i);
            self.button(v(166., y - 25.), v(1271., 83.), Action::Choice(i));
            if sel {
                c.fade(v(166., y - 25.), v(1271., 83.), alpha(WINE, 0.66), alpha(WINE, 0.), true);
            }
            c.icon(
                if recipe.meat == 0 { Glyph::Herb } else { Glyph::Horn },
                v(205., y + 17.),
                22.,
                if can { GOLD } else { GREY },
            );
            c.heading(257., y, recipe.name, 24., if sel { IVORY } else { SILVER });
            let effect = match (g.run.trophy(1), i) {
                (true, 1) => "Endless sprint for nine minutes.",
                (true, 2) => "Heal fully and gain 40 health for twelve minutes.",
                (true, 3) => "Deal 30% more damage for seven and a half minutes.",
                _ => recipe.effect,
            };
            c.text(257., y + 37., effect, 21., if can { SILVER } else { GREY });
            let cost = if g.run.crew_meal(i) {
                "Hot Rations    /    Edda's ingredients".to_owned()
            } else {
                format!("{} meat     /     {} redwort", recipe.meat, recipe.herbs)
            };
            c.right(1398., y + 17., &cost, 22., if can { GOLD } else { GREY });
            c.edge(168., y + 65., 1271., alpha(FAINT, 0.58));
        }
        c.right(
            1511.,
            867.,
            "Enter   Prepare and use     /     Hunt for meat and gather redwort along roads",
            18.,
            SILVER,
        );
    }
    pub(super) fn guide(&mut self, c: &mut Canvas, b: &crate::controls::Bindings) {
        for (i, name) in GUIDE_PAGES.into_iter().enumerate() {
            let p = v(79. + i as f32 * 207.5, 164.);
            let selected = i == self.guide_tab;
            self.button(p, v(197., 61.), Action::Choice(i));
            c.center(p.x + 98., p.y + 29., name, 24., if selected { GOLD } else { SILVER });
            c.rect(p.x, p.y + 59., 197., if selected { 3. } else { 1. }, if selected { GOLD } else { FAINT });
        }
        if self.guide_tab == 0 {
            let rows = if self.touch {
                [
                    ("Move", "Left stick"),
                    ("Look / steer", "Swipe right side"),
                    ("Sprint / boost", "Full forward"),
                    ("Crouch / brake", "Kneeling elf"),
                    ("Jump / glide", "Up arrow"),
                    ("Hire / leave snowmobile", "Use / Park"),
                    ("Interact / harvest", "Use"),
                    ("Heal", "Cross"),
                    ("Pause and save", "Pause"),
                    ("Class power", "Pack / Power"),
                    ("Fire and aim", "Drag bullet"),
                    ("Toggle optic", "Crosshair"),
                    ("Reload", "Circular arrow"),
                    ("Switch weapon", "Opposite arrows"),
                    ("Throw", "Pack / Grenade"),
                    ("Melee", "Pack / Knife"),
                    ("Tag targets", "Pack / Scan"),
                    ("Lure animals", "Pack / Bait"),
                    ("Call scout", "Pack / Scout"),
                    ("Atlas", "Folded map"),
                    ("Zoom / pan", "Pinch / drag"),
                    ("Biomes and enemies", "Atlas / Biomes & foes"),
                    ("Mark a destination", "Tap map"),
                    ("Arsenal", "Pack / Arsenal"),
                    ("Skills", "Pack / Skills"),
                    ("Class perks", "Skills / Class"),
                    ("Contracts", "Pack / Journal"),
                    ("Distract", "Pack / Stone"),
                    ("Guide", "Pause / Field guide"),
                    ("Laser / call Frostguard", "Pack / Beacon, Fire"),
                ]
            } else {
                [
                    ("Move", "{forward} {left} {back} {right}"),
                    ("Look / steer", "Mouse"),
                    ("Sprint / boost", "{sprint}"),
                    ("Crouch / slide / brake", if b.alt_crouch() { "Ctrl or C" } else { "{crouch}" }),
                    ("Jump / deploy glider in a fall", "{jump}"),
                    ("Hire / leave snowmobile", "{use}"),
                    ("Interact / harvest / takedown", "{use}"),
                    ("Heal with medkit", "{heal}"),
                    ("Pause / back", "Esc"),
                    ("Class power", "{ability}"),
                    ("Fire", "Left mouse"),
                    ("Aim / use optic", "Right mouse"),
                    ("Reload", "{reload}"),
                    ("Weapon slots", "1 – 4  /  Wheel"),
                    ("Throw / aim grenade", "Tap / hold {grenade}"),
                    ("Melee", "{knife}"),
                    ("Binoculars / tag targets", "Hold {scope}"),
                    ("Laser / call Frostguard", "{beacon}, then left click"),
                    ("Find / call / dismiss scout", "{scout}"),
                    ("Atlas / waypoint", "M"),
                    ("Biomes and enemies", "M, then N"),
                    ("Arsenal / gunsmith / armour", "I, then Tab or R"),
                    ("Skills", "K"),
                    ("Class perks", "K, then Tab"),
                    ("Contracts / journal", "J"),
                    ("Bait / distraction stone", "{bait}  /  {distract} or middle mouse"),
                    ("Guide", "F1"),
                    ("Quick save", "F5"),
                    ("FPS / fullscreen", "F3 / F11"),
                    ("Hide HUD", "H"),
                ]
            };
            for (i, (name, key)) in rows.iter().enumerate() {
                let x = 88. + (i / 10) as f32 * 483.;
                let y = 270. + (i % 10) as f32 * 53.;
                c.text(x, y, name, 22., SILVER);
                let key = b.explain(key);
                let space = 400. - c.width(name, Face::Body, 22., 0.);
                let size = 21. * (space / c.width(&key, Face::Body, 21., 0.)).min(1.);
                c.right(x + 420., y, &key, size, GOLD);
                c.edge(x, y + 23., 420., alpha(FAINT, 0.57));
            }
            c.center(
                800.,
                807.,
                "Mark open ground 5–160 m away. The Frostguard hold it for 45 seconds, then ride out. The beacon recharges in two minutes.",
                20.,
                TEAL,
            );
        } else {
            let entries = if self.guide_tab == 1 {
                [
                    (
                        "Last Hearth",
                        "Repel the ambush and escort both elves through the south gate. Follow Yrsa's orders through Cold Start. Track the next step in the journal.",
                    ),
                    (
                        "The four regions",
                        "Head northwest for Briar's End or mark a different town in the atlas. Gold diamonds guide you. Red towers belong to the enemy.",
                    ),
                    (
                        "Silence the horn",
                        "Shoot the red box or cut the alarm wire up close. Stop reinforcements for 25 extra scrap. Keep the garrison unaware for 55 instead.",
                    ),
                    (
                        "Free the town",
                        "Press {use} at a bound bell to reveal its defenders. Kill them all and press {use} there again to free the town and unlock fast travel.",
                    ),
                    (
                        "Hunt the wardens",
                        "Free three towns in a region. Get within 110 m to break the soul ward. Dodge the marked ground and slay the warden for a relic weapon.",
                    ),
                    (
                        "The Hollow King",
                        "Break all four seals. At the Crown of Midnight, fell Santa and shoot the heart inside the great bell before he rises again.",
                    ),
                ]
            } else if self.guide_tab == 2 {
                [
                    (
                        "Hunting",
                        "Crouch and use the bow or silenced Mercy. Press {use} near a fallen animal to take meat and hides. Bears and wolves will fight back.",
                    ),
                    (
                        "Fire and food",
                        "Gather redwort berries by the roads. Press {use} at a cooking fire to use a recipe. Prepared food takes effect immediately.",
                    ),
                    (
                        "Guns and armour",
                        "Use {use} on gold weapon drops or visit a town shop. Higher-level guns keep your ranks and kits. Weaker finds give ammo and scrap.",
                    ),
                    (
                        "Snowmobiles",
                        "Steer with {look}, boost with {sprint} and brake with {crouch}. Hold Fire on armed models. Watch gun heat and hull health. A wreck leaves you on foot.",
                    ),
                    (
                        "Fast travel",
                        "Right-click a haven, camp or surveyed lookout on the map to return. Press {use} atop a lookout to launch the glider. {sprint} dives.",
                    ),
                    (
                        "Rangers",
                        "Press {scout} to locate your first captive. {use} frees them. Use {scout} to call or dismiss a scout. Crouch to hold fire. {use} revives them with a medkit.",
                    ),
                ]
            } else if self.guide_tab == 3 {
                [
                    (
                        "Sawyer",
                        "The mill hands of Thornwald throw blades in a fan of three. Break their line of sight or slip through a gap at range.",
                    ),
                    (
                        "Rimeguard",
                        "Watch for the ice shield in the Mere. Flank it, shoot above the rim or pierce it with Hartpiercer. A strike from its axe slows you.",
                    ),
                    (
                        "Powder bearer",
                        "Cinder March troops wear lit kegs. A dead bearer blows up after a short delay. Shoot one in the middle of a group and keep moving.",
                    ),
                    (
                        "Cantor",
                        "The White Spine's priests mend up to three wounded elves. Follow the violet threads and kill the one with the halo first.",
                    ),
                    (
                        "The hunt",
                        "Hold {distract} or middle mouse and release to throw a stone. One idle sentry investigates. Crouch behind it for a silent takedown with {use}.",
                    ),
                    (
                        "The last post",
                        "Each town hides a letter in a hall chest. In the journal press Tab to read what the dead wrote or mark another hall to search.",
                    ),
                ]
            } else if self.guide_tab == 5 {
                [
                    (
                        "Choose your class",
                        "Choose a class before you start. Your hunter keeps it through New Game +. Review perks under Skills or start another hunter in a separate slot.",
                    ),
                    (
                        "Thirteen snowfields",
                        "Atlas / Biomes & foes shows local enemies. The first kill of each type earns 65 bonus XP. Red means at least six levels above you.",
                    ),
                    (
                        "Soldier",
                        "Move faster while aiming any gun. Use {ability} for Rally. Reload from reserves and restore stamina, then fire faster and take less damage.",
                    ),
                    (
                        "Marksman",
                        "The Vigil becomes a scoped rifle. Aim for the head. Use {ability} for Dead calm. Mark enemies in sight and aim to pierce shields and hit harder.",
                    ),
                    (
                        "Engineer",
                        "Grenades and launchers hit harder. Use {ability} on clear ground to deploy a sentry. It fires at enemies in sight up to 48 m away, even in a vault.",
                    ),
                    (
                        "Earn experience",
                        "Every 260 XP improves training, armour and shop stock. Guns keep their own level. Earn 15 skill points and class perks at levels 5, 12, 25 and 40.",
                    ),
                ]
            } else if self.guide_tab == 6 {
                [
                    (
                        "Find the gold quill",
                        "Free a town and look near the soul bell. Two elves take turns giving you work. Press {use} to speak and choose Accept quest.",
                    ),
                    (
                        "Follow a job",
                        "Open Town quests in your journal or atlas. Choose Track quest to put the next step on your compass. In the atlas, Show quest sites reveals all 48 locations.",
                    ),
                    (
                        "Hire a snowmobile",
                        "Finish Cold Start for Rune. Mark a machine in a free town on the atlas. Press {use} to hire for scrap, park or get back on for free. Armed tiers open at levels 6 and 10.",
                    ),
                    (
                        "Descend a vault",
                        "Walk through the skull arch. Your vehicle stays outside. Follow the gold route on the floor plan to the objective, then the teal route back up the stairs.",
                    ),
                    (
                        "Break the chains",
                        "Use {use} to recover a case or free a captive. Shoot red bindings to destroy them. Allies can kill marked officers. Work done before taking a job counts.",
                    ),
                    (
                        "The next bell",
                        "Return to the teal quill to collect your pay. The fifth job sends you to free another town. Sever its bell to finish the story and collect the bounty.",
                    ),
                ]
            } else {
                [
                    (
                        "Tracking",
                        "Follow hoofprints and paw marks in fresh snow. Wounded animals leave blood behind. Hold {scope} to tag game before it catches your scent.",
                    ),
                    (
                        "Set bait",
                        "Hold {bait} to aim, then release to throw one piece of meat. Wolves and bears follow the scent. If nothing answers, use {use} to take it back.",
                    ),
                    (
                        "An easy meal",
                        "Land bait beside a patrol. A hungry predator can attack the undead. Grave hounds leave their posts for meat but stay loyal to their masters.",
                    ),
                    (
                        "Tithe sleds",
                        "Santa stole the four hearth flames. Mark a gold flame on the atlas to track a moving sled. Shoot its lantern or ram it at full boost.",
                    ),
                    (
                        "The escort",
                        "Kill the escort that rises around a stranded sled. Press {use} there to recover its flame, 105 scrap, two hides and five extra maximum health.",
                    ),
                    (
                        "The Old Hunt",
                        "Press J then H to mark a legendary hunt. Read three signs with {use}, kill the beast and claim a trophy for a lasting benefit.",
                    ),
                ]
            };
            for (i, (title, line)) in entries.iter().enumerate() {
                let x = 97. + (i % 2) as f32 * 726.;
                let y = 285. + (i / 2) as f32 * 180.;
                c.diamond(v(x + 7., y), 6., GOLD);
                c.heading(x + 31., y, title, 26., IVORY);
                c.wrapped(x + 31., y + 49., &b.explain(line), 22., 602., SILVER);
            }
        }
        c.right(1512., 866., "Left / right    Turn page", 18., SILVER);
    }
}

pub(super) const GUIDE_PAGES: [&str; 7] =
    ["Controls", "The campaign", "Survival", "The dead", "The wilds", "Classes", "Town quests"];

pub(super) fn silhouette(c: &mut Canvas, p: Vec2, size: f32, style: Style, col: Color) {
    use Style::*;
    let pt = |a: f32, b: f32| p + v(a, b) * size;
    let mut stroke = |a: f32, b: f32, x: f32, y: f32, w: f32| c.line(pt(a, b), pt(x, y), w * size, col);
    match style {
        Pistol | Revolver => {
            stroke(-48., -16., 55., -16., 17.);
            stroke(32., -9., 28., 31., 23.);
            stroke(-11., -6., 0., 13., 4.);
            stroke(-1., 12., 22., 12., 4.);
            if style == Revolver {
                c.disk(pt(5., -12.), 17. * size, col);
            } else {
                stroke(-72., -15., -44., -15., 12.);
            }
        }
        Bow => {
            for i in [-1., 1.] {
                stroke(-92. * i, 28., -51. * i, -9., 6.);
                stroke(-51. * i, -9., 0., -19., 8.);
                stroke(-92. * i, 28., 0., 29., 2.);
            }
            stroke(0., 32., 0., -36., 4.);
        }
        Launcher => {
            stroke(-92., -12., 106., -12., 34.);
            stroke(-103., -11., -92., -11., 45.);
            stroke(20., -6., 17., 31., 19.);
            stroke(-61., -10., -56., 27., 14.);
        }
        _ => {
            let len = if style == Smg { 72. } else { 109. };
            stroke(-len, -9., -31., -9., 7.);
            stroke(-len - 4., -9., -len + 14., -9., 13.);
            stroke(-55., -6., 49., -6., 21.);
            stroke(34., -5., 45., 28., 16.);
            stroke(44., -6., len, 2., 15.);
            stroke(len - 26., 3., len, 9., 21.);
            if !matches!(style, Scatter | Long) {
                stroke(-16., -1., -25., 31., 21.);
            }
            if matches!(style, Long | Arc | Crossbow | Frost) {
                stroke(-20., -26., 47., -26., 12.);
                stroke(33., -22., 33., -10., 8.);
            }
            if matches!(style, Scatter | Auto | Fire) {
                stroke(-len, -1., -25., -1., 11.);
            }
            if style == Crossbow {
                stroke(-74., -38., -74., 25., 6.);
            }
            if style == Heavy {
                stroke(-21., 12., 28., 12., 24.);
            }
        }
    }
}

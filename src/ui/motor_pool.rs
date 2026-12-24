//! In-person transport quest and town vehicle selection.
use super::*;

impl Ui {
    pub(super) fn machinist(&mut self, c: &mut Canvas, g: &Game, w: &World) {
        self.speaker_frame(c, &w.allies[w.machinist()]);
        let (line, task, button) = match g.run.cold_start {
            ColdStart::Available => (
                "Our last courier crawled back through the north gate. His machine is still out there, half buried. Bring me the brass starter and I'll put your name on the crews' rolls.",
                "Salvage the starter",
                "Accept quest",
            ),
            ColdStart::Searching => (
                "Go straight through the north gate. Look left of the road for a wreck in the snow. The brass starter should still be warm.",
                "Salvage the starter",
                "Track wreck",
            ),
            ColdStart::Recovered => (
                "I know that nick in the brass. He carved his daughter's name into it. You've earned the right to hire a machine here and in every town you free.",
                "Give Rune the starter",
                "Unlock snowmobiles",
            ),
            ColdStart::Complete => return,
        };
        let x = 814.;
        c.icon(Glyph::Quill, v(x + 13., 119.), 17., GOLD);
        c.label(x + 54., 119., "LAST HEARTH     /     TRANSPORT", 17., GOLD);
        c.heading(x, 189., "Cold Start", 43., IVORY);
        c.edge(x, 235., 680., FAINT);
        c.wrapped(x, 281., line, 26., 679., SILVER);
        c.icon(Glyph::Snowmobile, v(x + 22., 456.), 21., GOLD);
        c.label(x + 65., 437., "UNLOCK", 15., GOLD);
        c.bold(x + 65., 474., "Snowmobiles in every free town", 26., IVORY);
        c.heading(x, 545., task, 28., IVORY);
        c.wrapped(
            x,
            591.,
            &format!(
                "Each new machine costs scrap. A Rook costs {HIRE_PRICE}. Remount a parked machine for free."
            ),
            21.,
            673.,
            SILVER,
        );
        c.edge(x, 659., 680., FAINT);
        c.icon(Glyph::Coin, v(x + 11., 700.), 11., GOLD);
        c.bold(x + 38., 700., &format!("{HIRE_PRICE} scrap     /     {STARTER_XP} XP"), 21., GOLD);
        self.command(c, v(x, 766.), 388., "Enter", button, Action::ConfirmQuest, true);
        self.command(c, v(x + 410., 766.), 268., "Esc", "Leave", Action::Back, true);
    }

    pub(super) fn hire(&mut self, c: &mut Canvas, g: &Game, w: &World, id: usize, pool_button: &str) {
        let start = -c.origin;
        c.rect(start.x, start.y, c.origin.x + 485., c.screen.y, alpha(INK, 0.96));
        c.fade(v(485., start.y), v(200., c.screen.y), alpha(INK, 0.96), alpha(INK, 0.), true);
        c.fade(start, v(c.screen.x, c.origin.y + 260.), INK, alpha(INK, 0.), false);
        c.fade(v(start.x, 514.), v(c.screen.x, 165.), alpha(INK, 0.), alpha(INK, 0.97), false);
        c.rect(start.x, 679., c.screen.x, 221. + c.origin.y, alpha(INK, 0.97));
        c.crest(v(102., 76.), 34., GOLD);
        c.heading(162., 78., "Motor pool", 42., IVORY);
        c.center_label(800., 76., &SITES[w.motor_pools[id].site].name.to_uppercase(), 19., GOLD);
        c.right(1512., 76., &format!("Level {}     /     {} scrap", g.run.level(), g.run.scrap), 23., IVORY);
        c.edge(68., 120., 1464., FAINT);
        let current = g.run.machine();
        c.label(
            82.,
            167.,
            if current.is_some() { "REPLACE SNOWMOBILE" } else { "HIRE A SNOWMOBILE" },
            17.,
            GOLD,
        );
        for (i, tier) in TIERS.into_iter().enumerate() {
            let spec = tier.specs();
            let action = Action::Choice(i);
            let active = i == self.selected;
            let locked = g.run.level() < spec.level;
            let y = 205. + i as f32 * 122.;
            let col = if active {
                IVORY
            } else if self.hovered == Some(action) {
                GOLD
            } else {
                SILVER
            };
            if active {
                c.fade(v(68., y), v(467., 113.), alpha(WINE, 0.74), alpha(WINE, 0.), true);
                c.rect(68., y, 3., 113., GOLD);
            }
            c.key(86., y + 37., &(i + 1).to_string(), col);
            c.heading(135., y + 37., spec.name, 26., col);
            c.right(
                514.,
                y + 37.,
                &format!("{} scrap", spec.price),
                21.,
                if spec.price > g.run.scrap { RED } else { GOLD },
            );
            if locked {
                c.icon(Glyph::Lock, v(98., y + 79.), 10., GREY);
            }
            c.text(
                135.,
                y + 79.,
                &format!("Lv {}    /    {} km/h    /    {} hull", spec.level, spec.speed, spec.hull),
                21.,
                if locked { GREY } else { SILVER },
            );
            c.edge(78., y + 113., 440., FAINT);
            self.button(v(68., y), v(463., 114.), action);
        }
        let tier = TIERS[self.selected];
        let spec = tier.specs();
        c.title(1041., 184., spec.name, 43., IVORY);
        c.center_label(
            1041.,
            232.,
            &format!("TIER 0{}     /     {}", self.selected + 1, spec.weapons.to_uppercase()),
            16.,
            GOLD,
        );
        let note = if let Some(gun) = tier.gun() {
            format!(
                "Hold Fire for {:.0} damage per shot. Fire in bursts to prevent overheating.",
                gun.damage * g.run.growth().damage
            )
        } else {
            "Built for travel. No mounted guns. Dismount to use your own weapons.".to_owned()
        };
        c.center(1041., 633., &note, 21., IVORY);
        for (j, (key, val)) in [
            ("BOOST", format!("{} km/h", spec.speed)),
            ("HULL", format!("{} HP", spec.hull)),
            ("WEAPONS", spec.weapons.to_owned()),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 733. + j as f32 * 308.;
            c.center_label(x, 682., key, 15., GOLD);
            c.center(x, 717., &val, 24., IVORY);
        }
        let info = if let Some(bike) = current {
            format!(
                "Return your {} ({:.0} hull) and pay full price for a new machine, or leave to keep yours.",
                bike.tier.specs().name,
                bike.hp.ceil()
            )
        } else {
            format!(
                "Get back on a parked machine for free. To replace it, stop at this bay and press {pool_button}."
            )
        };
        c.wrapped(82., 730., &info, 20., 466., SILVER);
        let eligible = g.run.level() >= spec.level;
        let funded = g.run.scrap >= spec.price;
        let keep = current.is_some_and(|bike| bike.pristine(tier));
        let status = if keep {
            "Already riding this model".to_owned()
        } else if !eligible {
            format!("Unlocks at level {}", spec.level)
        } else if !funded {
            format!("Need {} more scrap", spec.price - g.run.scrap)
        } else {
            format!("{} scrap left after hire", g.run.scrap - spec.price)
        };
        c.right(1072., 784., &status, 22., if eligible && funded { TEAL } else { GOLD });
        let verb = if current.is_some() { "Replace" } else { "Hire" };
        self.command(
            c,
            v(1110., 761.),
            386.,
            "Enter",
            &format!("{verb} for {} scrap", spec.price),
            Action::HireMachine,
            eligible && funded && !keep,
        );
        c.edge(68., 836., 1464., FAINT);
        c.key(79., 866., "Esc", IVORY);
        c.bold(143., 866., "Leave", 20., SILVER);
        self.button(v(69., 837.), v(310., 58.), Action::Back);
        c.right(1514., 866., "1 – 4    Preview model", 19., SILVER);
    }
}

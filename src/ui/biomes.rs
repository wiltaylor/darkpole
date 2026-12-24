use super::*;
use Biome::*;

pub(super) fn swatch(b: Biome) -> Color {
    match b {
        Lanternwood => 0x68b698ff,
        Bloodthorn => 0xc95564ff,
        Whitebark => 0xc7dbebff,
        Glassfall => 0x59baf6ff,
        Leviathan => 0x91d7d1ff,
        Drowned => 0x2791a2ff,
        Basalt => 0xf56e49ff,
        Foundry => 0xcb8c4aff,
        Bloom => 0xb8d65dff,
        Choir => 0x997fddff,
        Rookery => 0x6e85b4ff,
        Marrow => 0xcb7ca4ff,
        Crown => 0xf12c32ff,
    }
}

impl Ui {
    pub(super) fn biomes(&mut self, c: &mut Canvas, g: &Game) {
        let run = &g.run;
        let b = BIOMES[self.selected];
        let site = SITES[b.seat()];
        let region = if b == Crown { "THE BLACK THRONE".into() } else { REGIONS[site.region].to_uppercase() };
        self.portrait_frame(c, run, "Biomes", "FIELD ATLAS    /    THE UNDEAD");
        let defeated = run.stats.revenants.iter().filter(|&&n| n > 0).count();
        c.label(88., 156., "SNOWFIELDS", 16., GOLD);
        c.icon(Glyph::Skull, v(268., 156.), 9., TEAL);
        c.bold(286., 156., &format!("{defeated} / {}", BIOMES.len()), 18., TEAL);
        c.right(462., 156., "AREA LEVEL", 16., GOLD);
        for (n, area) in BIOMES.into_iter().enumerate() {
            let y = 185. + n as f32 * 48.7;
            let act = Action::Choice(n);
            let selected = area == b;
            let level = area.danger(run.veteran);
            let tint = swatch(area);
            if selected {
                c.fade(v(68., y), v(425., 48.), alpha(tint, 0.26), alpha(tint, 0.02), true);
                c.rect(68., y, 3., 48., tint);
            }
            let text = if selected {
                IVORY
            } else if self.hovered == Some(act) {
                GOLD
            } else {
                SILVER
            };
            c.diamond(v(98., y + 24.), 6., tint);
            if g.biome == area {
                c.rhombus(v(98., y + 24.), 12., 1.7, tint);
            }
            c.bold(127., y + 24., area.name(), 22., text);
            if run.stats.revenants[n] > 0 {
                c.icon(Glyph::Skull, v(382., y + 24.), 9., TEAL);
            }
            c.right(459., y + 24., &format!("Lv {level}"), 20., danger_tint(run, level));
            c.edge(83., y + 48., 389., alpha(FAINT, if n % 3 == 2 { 0.83 } else { 0.28 }));
            self.button(v(68., y), v(415., 48.5), act);
        }
        c.center_label(800., 157., &region, 16., GOLD);
        c.title(800., 201., b.name(), 35., IVORY);
        let x = 1103.;
        let width = 408.;
        let enemy = b.foe();
        // Even when the town is free the original guard still exists.
        // This keeps XP, health and rank in sync with the actual encounter.
        let guard = g.actors.iter().find(|a| a.group == Group::Guard(b.seat()) && a.kind == Kind::Revenant(b));
        c.label(x, 157., "LOCAL ENEMY", 16., GOLD);
        let count = run.stats.revenants[b as usize];
        if count > 0 {
            c.right(x + width, 157., &format!("{count} slain"), 20., TEAL);
        } else {
            c.right(x + width, 157., &format!("First kill   +{FIRST_KILL_XP} XP"), 19., GOLD);
        }
        c.heading(x, 207., enemy.name, 33., IVORY);
        if let Some(a) = guard {
            let (xp, scrap) = a.reward();
            c.bold(
                x,
                251.,
                &format!("{}    /    Lv {}", a.rank.name(), a.level),
                22.,
                danger_tint(run, a.level),
            );
            c.right(x + width, 251., &format!("{:.0} HP", a.max_hp().ceil()), 22., IVORY);
            c.edge(x, 285., width, FAINT);
            c.label(x, 326., "HOW TO FIGHT", 16., GOLD);
            c.wrapped(x, 373., enemy.counter, 23., width, IVORY);
            c.edge(x, 493., width, FAINT);
            for (i, (name, value)) in [
                ("Attack range", format!("{:.0} m", enemy.reach)),
                ("Wind-up", format!("{:.2} s", enemy.windup)),
                ("Base reward", format!("{xp} XP    /    {scrap} scrap")),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 529. + i as f32 * 44.;
                c.text(x, y, name, 21., SILVER);
                c.right(x + width, y, &value, 21., IVORY);
            }
        }
        c.edge(x, 658., width, FAINT);
        let label = if run.free[b.seat()] {
            "LIBERATED"
        } else if !run.open(b.seat()) {
            "SEALED"
        } else {
            "OCCUPIED"
        };
        c.label(x, 696., label, 16., if run.free[b.seat()] { TEAL } else { GOLD });
        c.heading(x, 746., site.name, 27., IVORY);
        c.text(
            x,
            790.,
            &format!("{} from here", atlas::distance(site.pos.distance(run.pos.flat()))),
            21.,
            SILVER,
        );
        self.command(
            c,
            v(622., 757.),
            356.,
            "Enter",
            if b == Crown { "Mark throne" } else { "Mark town" },
            Action::MarkBiome,
            true,
        );
        c.edge(68., 836., 1464., FAINT);
        c.key(79., 866., "Esc", IVORY);
        c.bold(143., 866., "Atlas", 20., SILVER);
        self.button(v(69., 837.), v(310., 58.), Action::Back);
        c.rhombus(v(386., 866.), 12., 1.7, swatch(g.biome));
        c.diamond(v(386., 866.), 6., swatch(g.biome));
        c.bold(414., 866., "You are here", 19., SILVER);
        for (i, (text, col)) in
            [("Up to 2 levels above", TEAL), ("3 to 5 levels above", GOLD), ("6+ levels above", RED)]
                .into_iter()
                .enumerate()
        {
            let x = 738. + i as f32 * 292.;
            c.disk(v(x, 866.), 5., col);
            c.bold(x + 17., 866., text, 19., col);
        }
    }
}

use super::*;
impl Ui {
    pub(super) fn draw_hunts(&mut self, c: &mut Canvas, g: &Game, b: &crate::controls::Bindings) {
        let r = self.selected;
        let beast = &LEGENDS[r];
        let stage = g.run.hunts[r];
        let p = -c.origin;
        c.rect(p.x, p.y, c.origin.x + 541., c.screen.y, alpha(INK, 0.93));
        c.fade(v(541., p.y), v(313., c.screen.y), alpha(INK, 0.93), alpha(INK, 0.), true);
        c.fade(p, v(c.screen.x, 197. + c.origin.y), alpha(INK, 0.97), alpha(INK, 0.), false);
        c.fade(v(p.x, 627.), v(c.screen.x, 273. + c.origin.y), alpha(INK, 0.), alpha(INK, 0.99), false);
        c.crest(v(99., 76.), 34., GOLD);
        c.heading(159., 78., "The Old Hunt", 41., IVORY);
        let count = g.run.hunts.iter().filter(|&&h| h == HuntStage::Taken).count();
        c.right(1513., 76., &format!("Journal    /    {count} of 4 trophies"), 22., SILVER);
        c.edge(68., 120., 1460., FAINT);
        for (id, l) in LEGENDS.iter().enumerate() {
            let y = 175. + id as f32 * 55.;
            let selected = r == id;
            let claimed = g.run.trophy(id);
            if self.hovered == Some(Action::Choice(id)) && !selected {
                c.rect(77., y - 24., 509., 48., alpha(GREY, 0.19));
            }
            if selected {
                c.fade(v(78., y - 24.), v(520., 48.), alpha(WINE, 0.78), alpha(WINE, 0.), true);
                c.rect(77., y - 24., 3., 48., GOLD);
            }
            c.icon(
                if claimed { Glyph::Crown } else { Glyph::Horn },
                v(107., y),
                12.,
                if claimed {
                    TEAL
                } else if selected {
                    GOLD
                } else {
                    GREY
                },
            );
            c.heading(138., y, l.name, 22., if selected { IVORY } else { SILVER });
            c.right(582., y, REGIONS[id], 18., if selected { GOLD } else { GREY });
            self.button(v(77., y - 26.), v(516., 52.), Action::Choice(id));
        }
        c.edge(81., 391., 509., FAINT);
        c.label(86., 431., &beast.title.to_uppercase(), 17., GOLD);
        c.wrapped(85., 473., beast.story, 22., 517., SILVER);
        c.wrapped(85., 623., beast.warning, 21., 516., IVORY);
        c.label(86., 732., &beast.trophy.to_uppercase(), 17., if g.run.trophy(r) { TEAL } else { GOLD });
        c.text(85., 773., beast.benefit, 23., IVORY);
        let action = stage.action(r);
        let progress = if let Some(i) = stage.clue() {
            format!("SIGN {} OF 3    /    {}", i + 1, action.to_uppercase())
        } else {
            action.to_uppercase()
        };
        c.center_label(1125., 746., &progress, 17., GOLD);
        let tip = if stage.clue().is_some() {
            b.explain("Follow the blue tracks. Press {use} at the sign.").into_owned()
        } else if stage == HuntStage::Taken {
            "Your trophy hangs at the fire in Last Hearth.".to_string()
        } else {
            b.explain("Use {use} to claim the trophy from the kill.").into_owned()
        };
        c.center(1125., 788., &tip, 21., SILVER);
        c.edge(68., 836., 1460., FAINT);
        c.key(75., 865., "ESC", IVORY);
        c.bold(136., 865., "Journal", 19., SILVER);
        self.button(v(70., 841.), v(230., 47.), Action::Back);
        self.command(
            c,
            v(356., 843.),
            302.,
            "Enter",
            "Track in the field",
            Action::MarkHunt,
            stage != HuntStage::Taken,
        );
        c.right(1513., 865., "W / S    Select animal", 19., SILVER);
    }
}

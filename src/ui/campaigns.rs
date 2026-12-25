//! Choose a save without changing the active world until the player commits.
//! Starting a new game over an occupied slot is a separate confirmation.
use super::*;
use crate::save::{SLOT_COUNT, Slot};

#[derive(Default)]
pub(super) struct Restart {
    pub destination: usize,
    pub source: Option<usize>,
    pub class: Option<Class>,
}
impl Ui {
    /// Pick up the current hunter's gear when several campaigns are complete.
    pub(super) fn plus_source(&self) -> Option<usize> {
        let won = |&i: &usize| self.campaigns.slots[i].run.as_ref().is_some_and(|r| r.free[CITADEL]);
        std::iter::once(self.campaigns.active).chain(0..SLOT_COUNT).find(won)
    }
    fn enter_campaign(&mut self, id: usize, g: &mut Game) {
        self.map = atlas::Atlas::default();
        self.trail = Trail::default();
        self.campaigns.active = id;
        self.open(Play, g);
        self.save_requested = true;
    }
    pub(super) fn resume_campaign(&mut self, w: &World, g: &mut Game) {
        let id = self.selected;
        let slot = &self.campaigns.slots[id];
        if let Some(run) = &slot.run {
            if id != self.campaigns.active {
                *g = Game::new(w, run.clone());
            }
        } else if slot.damaged {
            self.hint("Unable to load this slot. Restore a backup or select New campaign.");
            return;
        } else {
            self.open(Classes, g);
            return;
        }
        self.enter_campaign(id, g);
    }
    pub(super) fn request_restart(&mut self, g: &mut Game, plus: bool) {
        if !plus {
            self.open(Classes, g);
            return;
        }
        let Some(id) = self.plus_source() else {
            self.hint("Defeat the Hollow King to unlock New Game +");
            return;
        };
        self.restart = Restart { destination: self.selected, source: Some(id), class: None };
        self.open(Confirm, g);
    }
    pub(super) fn choose_class(&mut self, w: &World, g: &mut Game) {
        if self.in_game || self.page != Classes || self.restart.class.is_none() {
            return;
        }
        if self.campaigns.slots[self.restart.destination].empty() {
            self.restart_campaign(w, g);
        } else {
            self.open(Confirm, g);
        }
    }
    pub(super) fn restart_campaign(&mut self, w: &World, g: &mut Game) {
        let run = match self.restart.source {
            Some(i) => {
                let Some(r) = self.campaigns.slots[i].run.as_ref().filter(|r| r.free[CITADEL]) else {
                    self.hint("No completed campaign found");
                    return;
                };
                r.reprise(w)
            }
            None => {
                let Some(class) = self.restart.class else { return };
                Run::new(w, class)
            }
        };
        *g = Game::new(w, run);
        self.enter_campaign(self.restart.destination, g);
    }
    pub(super) fn draw_confirm(&mut self, c: &mut Canvas) {
        let i = self.restart.destination;
        let plus = self.restart.source.is_some();
        let replace = !self.campaigns.slots[i].empty();
        c.fill(alpha(INK, 0.84));
        c.paper(350., 168., 900., 568., alpha(DARK, 0.98));
        c.outline(350., 168., 900., 568., FAINT);
        c.crest(v(800., 247.), 45., GOLD);
        c.title(800., 346., if plus { "New Game +" } else { "New campaign" }, 48., IVORY);
        let detail = if replace {
            format!("This will replace the campaign in slot {}.", i + 1)
        } else {
            format!("Begin a new campaign in slot {}.", i + 1)
        };
        c.center(800., 414., &detail, 26., if replace { RED } else { GOLD });
        if let Some(source) = self.restart.source {
            c.center(
                800.,
                464.,
                &format!(
                    "Keep your {} from slot {} with all gear, upgrades, XP and skills.",
                    self.campaigns.slots[source].run.as_ref().unwrap().class().name(),
                    source + 1
                ),
                22.,
                SILVER,
            );
            c.center(
                800.,
                496.,
                &format!("Enemy levels rise by {VETERAN_LEVELS}. Extra guards defend each bell."),
                22.,
                SILVER,
            );
        } else if let Some(class) = self.restart.class {
            c.center(800., 464., &format!("Begin as a {}. Your class is permanent.", class.name()), 24., IVORY);
            c.center(800., 496., "Progress in the old campaign will be lost.", 21., SILVER);
        }
        c.divider(v(800., 540.), 532., FAINT);
        self.rows(c, &["Go back", if replace { "Replace save" } else { "Begin" }], 633., 594., 68.);
    }

    pub(super) fn draw_campaigns(&mut self, c: &mut Canvas) {
        c.label(90., 170., "SELECT A SLOT", 17., GOLD);
        c.right(1513., 170., "Each campaign has its own checkpoint and backup.", 20., SILVER);
        for id in 0..SLOT_COUNT {
            let origin = v(88., 210. + id as f32 * 160.);
            let selected = id == self.selected;
            let hovered = self.hovered == Some(Action::Choice(id));
            let active = id == self.campaigns.active && self.campaigns.current().is_some();
            slot_row(c, origin, &self.campaigns.slots[id], id, selected, hovered, active);
            self.button(origin, v(1424., 142.), Action::Choice(id));
        }
        let slot = &self.campaigns.slots[self.selected];
        let empty = slot.empty();
        let damaged = slot.damaged && slot.run.is_none();
        self.command(
            c,
            v(88., 718.),
            300.,
            "Enter",
            if empty { "Choose class" } else { "Continue" },
            Action::ResumeCampaign,
            !damaged,
        );
        if !empty {
            self.command(c, v(414., 718.), 235., "N", "New campaign", Action::Restart(false), true);
        } else {
            c.text(414., 740., "Your class is permanent for this campaign.", 20., SILVER);
        }
        if let Some(i) = self.plus_source() {
            self.command(c, v(1238., 718.), 274., "G", "New Game +", Action::Restart(true), true);
            c.right(1218., 740., &format!("Carry over from slot {}", i + 1), 20., GOLD);
        }
        c.right(1512., 865., "W / S     Select slot         Enter     Play", 18., SILVER);
    }
}

fn slot_row(c: &mut Canvas, p: Vec2, slot: &Slot, id: usize, selected: bool, hovered: bool, active: bool) {
    let (x, y) = (p.x, p.y);
    let edge = if selected {
        GOLD
    } else if hovered {
        SILVER
    } else {
        alpha(FAINT, 0.62)
    };
    c.paper(x, y, 1424., 142., if selected { 0x192228ff } else { 0x090e14ee });
    if selected {
        c.fade(p, v(472., 142.), alpha(WINE, 0.56), alpha(WINE, 0.), true);
        c.rect(x, y, 4., 142., GOLD);
    }
    c.outline(x, y, 1424., 142., edge);
    c.center_label(x + 72., y + 40., "SLOT", 15., if selected { GOLD } else { GREY });
    c.title(x + 72., y + 86., &format!("0{}", id + 1), 42., if selected { IVORY } else { SILVER });
    c.rect(x + 141., y + 23., 1., 96., FAINT);
    let Some(run) = &slot.run else {
        c.icon(
            if slot.damaged { Glyph::Lock } else { Glyph::Flame },
            v(x + 275., y + 71.),
            24.,
            if slot.damaged { RED } else { FAINT },
        );
        c.heading(
            x + 421.,
            y + 71.,
            if slot.damaged { "Unreadable save" } else { "Empty slot" },
            29.,
            if slot.damaged { RED } else { GREY },
        );
        if slot.damaged {
            c.right(x + 1384., y + 71., "Restore a backup or start a new campaign", 20., SILVER);
        }
        return;
    };
    // Render a real map excerpt from this checkpoint, including a bearing.
    let size = v(224., 110.);
    let center = v(x + 275., y + 71.);
    let span = size * 5.6 / (LIMIT * 2.);
    let location = run.pos.flat() / (LIMIT * 2.) + 0.5;
    let uv = (location - span * 0.5).clamp(Vec2::ZERO, Vec2::ONE - span);
    let top_left = center - size * 0.5;
    c.map(top_left, size, uv, span);
    c.outline(top_left.x, top_left.y, size.x, size.y, FAINT);
    let marker = top_left + ((location - uv) / span * size).clamp(Vec2::splat(12.), size - 12.);
    let f = heading(run.yaw);
    c.disk(marker, 12., alpha(INK, 0.64));
    c.tri(marker + f * 11., marker - f * 7. + f.perp() * 7., marker - f * 7. - f.perp() * 7., GOLD);

    let mode = if run.veteran { "NEW GAME +" } else { "CAMPAIGN" };
    let mode = if active { format!("{mode}     /     ACTIVE") } else { mode.to_owned() };
    c.label(x + 421., y + 36., &mode, 15., if active { GOLD } else { SILVER });
    c.heading(x + 420., y + 75., run.location_name(), 29., IVORY);
    let minutes = run.seconds as u32 / 60;
    c.text(
        x + 421.,
        y + 109.,
        &format!(
            "{}    /    Level {}    /    {} h {:02} min",
            run.class().name(),
            run.level(),
            minutes / 60,
            minutes % 60
        ),
        18.,
        SILVER,
    );
    c.label(x + 859., y + 46., "TOWNS", 16., SILVER);
    c.heading(x + 858., y + 91., &format!("{} / {}", run.towns(), TOWNS), 26., IVORY);
    c.label(x + 1030., y + 46., "SEALS", 16., SILVER);
    for r in 0..4 {
        let pos = v(x + 1039. + r as f32 * 30., y + 91.);
        c.rhombus(pos, 10., 1.7, if run.free[keep(r)] { TEAL } else { GREY });
        if run.free[keep(r)] {
            c.diamond(pos, 6., TEAL);
        }
    }
    let (label, color) = if slot.damaged {
        ("Backup restored", GOLD)
    } else if run.free[CITADEL] {
        ("Dawn returned", TEAL)
    } else {
        ("In progress", SILVER)
    };
    c.right(x + 1384., y + 71., label, 22., color);
}

use super::*;
use crate::controls::{BINDS, CAPTIONS};

pub(super) const LEFT: usize = 10;
pub(super) const KEY_ROWS: usize = BINDS.len() + 3;
const AIM: usize = BINDS.len();
const SPRINT: usize = AIM + 1;
const CROUCH: usize = AIM + 2;

impl Ui {
    pub(super) fn show_keys(&mut self, g: &mut Game) {
        self.keys_open = !self.keys_open;
        self.listening = None;
        self.selected = 0;
        self.hovered = None;
        self.hot.clear();
        self.feedback = None;
        g.cue(Sound::Page);
    }
    pub(super) fn key_choice(&mut self, i: usize, g: &mut Game, settings: &mut Settings) {
        let b = &mut settings.bindings;
        self.feedback = None;
        match i {
            AIM => b.toggle_aim = !b.toggle_aim,
            SPRINT => b.toggle_sprint = !b.toggle_sprint,
            CROUCH => b.toggle_crouch = !b.toggle_crouch,
            _ => {
                self.listening = Some(i);
                g.cue(Sound::Click);
                return;
            }
        }
        self.settings_due = true;
        g.cue(Sound::Click);
    }
    pub(super) fn capture_key(&mut self, i: usize, g: &mut Game, settings: &mut Settings, input: &Commands) {
        if input.key(Key::Escape) || input.pointer.right {
            self.listening = None;
            self.feedback = None;
            g.cue(Sound::Click);
        } else if let Some(&k) = input.keys.iter().min() {
            if settings.bindings.rebind(BINDS[i], k) {
                self.listening = None;
                self.settings_due = true;
                g.cue(Sound::Click);
                self.hint(format!("{}    /    {}", CAPTIONS[i], settings.bindings.key_name(BINDS[i])));
            } else {
                self.hint("Reserved or unavailable    /    choose another key");
            }
        }
    }
    pub(super) fn keymap(&mut self, c: &mut Canvas, settings: &Settings) {
        let b = &settings.bindings;
        let mode = |v| if v { "Toggle" } else { "Hold" };
        c.label(114., 172., "MOVEMENT AND INTERACTION", 18., GOLD);
        c.label(847., 172., "COMBAT AND ACCESSIBILITY", 18., GOLD);
        for i in 0..KEY_ROWS {
            let (name, key) = match i {
                AIM => ("Aim with right mouse", mode(b.toggle_aim)),
                SPRINT => ("Sprint mode", mode(b.toggle_sprint)),
                CROUCH => ("Crouch mode", mode(b.toggle_crouch)),
                _ => (CAPTIONS[i], b.key_name(BINDS[i])),
            };
            let (x, row) = if i < LEFT { (112., i) } else { (845., i - LEFT) };
            let p = v(x, 217. + row as f32 * 44.);
            let active = self.selected == i;
            if active {
                c.fade(p - v(12., 22.), v(650., 44.), alpha(WINE, 0.71), alpha(WINE, 0.09), true);
            }
            c.bold(p.x + 13., p.y, name, 23., if active { IVORY } else { SILVER });
            let label = if self.listening == Some(i) { "Press a key" } else { key };
            c.right(p.x + 607., p.y, label, 22., if active { IVORY } else { GOLD });
            c.edge(p.x, p.y + 22., 622., alpha(FAINT, 0.47));
            self.button(p - v(12., 22.), v(650., 43.), Action::Choice(i));
        }
        if let Some(i) = self.listening {
            c.center(
                800.,
                735.,
                &format!("Assign {}    /    Esc or right click to cancel", CAPTIONS[i]),
                24.,
                IVORY,
            );
            c.center(
                800.,
                783.,
                "Keys already in use swap actions. Menu shortcuts, function keys and slots 1–4 stay fixed.",
                20.,
                SILVER,
            );
        } else {
            c.text(
                114.,
                735.,
                "Choose an action with Enter or a click. Assigning a key already in use swaps actions.",
                21.,
                SILVER,
            );
            c.text(
                114.,
                775.,
                "Physical key positions use QWERTY labels. Both Shift keys and both Ctrl keys work.",
                19.,
                GREY,
            );
            self.command(c, v(1071., 708.), 388., "R", "Reset controls", Action::Reset, true);
            self.command(c, v(1071., 768.), 388., "TAB", "General settings", Action::Keymap, true);
        }
    }
}

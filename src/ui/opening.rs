//! The truck ride keeps the world visible. Bring up the combat HUD on landing.
use super::*;
use crate::controls::Bindings;
use glam::Vec3;

impl Ui {
    pub(super) fn truck_ride(&self, c: &mut Canvas, g: &Game, hints: bool) {
        let t = g.run.seconds;
        let k = smooth(DISEMBARK, IMPACT + 1.26, t);
        let height = (48. + c.origin.y * 0.31) * k;
        let top = -c.origin;
        let bottom = top + c.screen;
        c.rect(top.x, top.y, c.screen.x, height, INK);
        c.rect(top.x, bottom.y - height, c.screen.x, height, INK);
        c.fade(top + v(0., height), v(c.screen.x, 233.), alpha(INK, 0.69 * k), alpha(INK, 0.), false);
        c.fade(
            v(top.x, bottom.y - height - 249.),
            v(c.screen.x, 249.),
            alpha(INK, 0.),
            alpha(INK, 0.85 * k),
            false,
        );
        let title = smooth(4.85, 3.64, t);
        c.center_label(800., 92., "PROLOGUE     /     THE SOUTH ROAD", 16., alpha(GOLD, title));
        c.title(802., 147., ORDERS[0], 48., alpha(INK, title));
        c.title(800., 145., ORDERS[0], 48., alpha(IVORY, title));
        c.divider(v(800., 194.), 307., alpha(FAINT, title));
        if hints {
            let line = if self.touch { "SWIPE TO LOOK" } else { "MOUSE    /    LOOK AROUND" };
            c.center_label(800., top.y + height * 0.5, line, 13., alpha(SILVER, title));
        }
        if let Some(a) = &g.dialogue {
            let y = if self.touch { 697. } else { 753. };
            c.center_label(800., y + 1., &a.title.to_uppercase(), 17., INK);
            c.center_label(800., y, &a.title.to_uppercase(), 17., GOLD);
            c.center(801., y + 41., &a.line, 24., INK);
            c.center(800., y + 39., &a.line, 24., IVORY);
        }
    }

    pub(super) fn convoy_hints(&self, c: &mut Canvas, g: &Game, b: &Bindings) {
        let hint = match g.run.opening {
            Opening::Ambush { .. } if self.touch => "Aim    /    Hold Fire to shoot".to_string(),
            Opening::Ambush { .. } => {
                format!("RMB   Aim       LMB   Fire       {}   Reload", b.name(crate::controls::Bind::Reload))
            }
            Opening::Escort { .. } if self.touch => "Push the stick forward to walk or sprint".to_string(),
            Opening::Escort { .. } => format!(
                "{}   Walk forward       {}   Sprint",
                b.name(crate::controls::Bind::Forward),
                b.name(crate::controls::Bind::Sprint)
            ),
            _ => return,
        };
        let y = 833.;
        let width = c.width(&hint, Face::Bold, 18., 0.) + 45.;
        c.rect(800. - width * 0.5, y - 18., width, 36., alpha(INK, 0.71));
        c.center(800., y, &hint, 18., IVORY);
    }

    /// Keep a single labelled goal visible in the busy fortress. The two
    /// passengers retain their own markers while on the road.
    pub(super) fn opening_markers(&self, c: &mut Canvas, w: &World, g: &Game, cam: Camera) {
        let r = &g.run;
        let opening = r.opening;
        let mut marker = |offset: Vec2, h: f32, label: &str, icon: Glyph, color: Color| {
            let at = w.ground(SITES[HOME].pos + offset) + Vec3::Y * h;
            if at.distance_squared(cam.eye) > 56. * 56. {
                return;
            }
            let Some(uv) = cam.on_screen(at) else { return };
            let p = uv * c.screen - c.origin;
            if !(62. ..1538.).contains(&p.x) || !(125. ..749.).contains(&p.y) {
                return;
            }
            c.disk(p, 14., alpha(INK, 0.89));
            c.ring(p, 14., 1.2, color);
            c.icon(icon, p, 9., color);
            let width = c.width(label, Face::Bold, 17., 0.) + 22.;
            c.rect(p.x - width * 0.5, p.y - 44., width, 24., alpha(INK, 0.83));
            c.center(p.x, p.y - 32., label, 17., IVORY);
        };
        for (id, name) in CREW.into_iter().enumerate() {
            let offset = opening.crew_offset(id);
            if opening.crew_task(id) {
                marker(offset, 2.06, name, Glyph::Quill, GOLD);
            } else if matches!(opening, Opening::Escort { .. })
                || matches!(opening, Opening::Ambush { .. }) && g.combat <= 0.
            {
                marker(offset, 2.1, name, if id == 0 { Glyph::Cross } else { Glyph::Ranger }, TEAL);
            }
        }
        match opening {
            Opening::Supplies => marker(SUPPLIES_OFFSET, 1.57, "Dressings", Glyph::Cache, GOLD),
            Opening::Broth => marker(POT_OFFSET, 1.78, "Hunters' broth", Glyph::Camp, GOLD),
            Opening::Watch { .. } => {
                for (id, at) in WATCH_FIRES.into_iter().enumerate() {
                    if !opening.fire_lit(id) {
                        marker(at, 2.14, "Watch fire", Glyph::Flame, GOLD);
                    }
                }
            }
            _ => (),
        }
    }
}

use super::atlas::{cursor, distance, site_color};
use super::*;
use crate::controls::{Bind, Bindings};
use crate::world::PointKind;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

const CENTER: Vec2 = Vec2::new(800., 450.);
impl Ui {
    pub(super) fn hud(&mut self, c: &mut Canvas, w: &World, g: &Game, settings: &Settings, cam: Camera) {
        let run = &g.run;
        if run.opening == Opening::Truck {
            self.truck_ride(c, g, settings.hints);
            return;
        }
        let b = &settings.bindings;
        let scope = run.gun().scoped() && g.hands.ads > 0.82;
        let scan = g.hands.focus > 0.74;
        let focus = scope || scan;
        // Touch buttons are positioned relative to the viewport. Anchor
        // status panels to the same edges on taller tablet screens, keeping
        // world markers and the scope centred in the camera.
        let pad = if self.touch { Vec2::Y * c.origin.y } else { Vec2::ZERO };
        if focus {
            reticle(c, g, scope, pad);
        } else {
            c.fade(-c.origin, v(c.screen.x, 190. + c.origin.y), alpha(INK, 0.66), alpha(INK, 0.), false);
            c.fade(
                v(-c.origin.x, 719.),
                v(c.screen.x, 181. + c.origin.y),
                alpha(INK, 0.),
                alpha(INK, 0.82),
                false,
            );
            c.translated(-pad, |c| {
                self.compass(c, w, g);
                self.objective(c, b, g, w);
                self.support_status(c, b, g);
            });
            c.translated(pad, |c| self.status(c, w, g, b));
        }
        c.translated(-pad, |c| self.class_status(c, b, g));
        let dot = cam.forward();
        let (size, shift) = (c.screen, c.origin);
        let project = |q| cam.on_screen(q).map(|v| v * size - shift);
        if !focus && g.hands.ads < 0.35 {
            let mut label = None;
            let mut best = f32::INFINITY;
            for (i, d) in run.drops.iter().enumerate() {
                let wanted = d.better(run);
                let dist = d.pos.distance(cam.eye);
                if dist > if wanted { 34. } else { 10. } {
                    continue;
                }
                let p = d.pos + Vec3::Y * 1.08;
                let Some(q) = project(p) else { continue };
                if !w.visible(cam.eye, p) {
                    continue;
                }
                if !wanted {
                    c.icon(Glyph::Coin, q, 9., alpha(SILVER, 0.82));
                    continue;
                }
                c.diamond(q, 19., alpha(INK, 0.9));
                c.rhombus(q, 18., 1.7, GOLD);
                super::menus::silhouette(c, q, 0.125, run.issued(d.id).style, GOLD);
                let score = q.distance(CENTER) + dist * 5.;
                if score < best && score < 446. && g.prompt != Some(Interaction::Weapon(i)) {
                    best = score;
                    label = Some((d, q));
                }
            }
            // A single name plate keeps a stack of drops readable.
            if let Some((d, q)) = label {
                let tag = if run.gun_levels[d.id] > 0 { "UPGRADE" } else { "NEW" };
                let text = format!("{tag}    /    {}    LV {}", run.issued(d.id).name, d.level);
                let q = if q.y - CENTER.y < 75. && (q.x - CENTER.x).abs() < 126. {
                    q.min(v(q.x, CENTER.y + 7.))
                } else {
                    q
                };
                let width = c.width(&text, Face::Bold, 17., 0.) + 28.;
                c.rect(q.x - width * 0.5, q.y - 54., width, 29., alpha(INK, 0.89));
                c.center(q.x, q.y - 39., &text, 17., GOLD);
            }
        }
        let mut closest_focused = None;
        let mut focus_score = 0.955;
        let mut seen = 0f32;
        for &i in &g.active {
            let a = &g.actors[i];
            let d = a.pos.distance(cam.eye);
            let dir = (a.center() - cam.eye).normalize_or_zero();
            let aim = dot.dot(dir);
            if a.hp <= 0. {
                if !a.looted
                    && d < if a.kind.wild() { 65. } else { 12. }
                    && let Some(q) = project(a.pos + Vec3::Y * 0.61)
                {
                    c.icon(if a.kind.wild() { Glyph::Hide } else { Glyph::Cache }, q, 8., alpha(IVORY, 0.72));
                }
                continue;
            }
            if !a.kind.passive() {
                seen = seen.max(a.notice);
            }
            if !g.alive(i) || d > SIGHT_RANGE {
                continue;
            }
            let tagged = a.tagged > 0.
                || scan
                || scope && g.warded(i)
                || a.kind.wild() && run.has(Skill::Tracker) && d < 90.;
            let sighted = d < 48. && a.can_see && a.aware() && !a.kind.passive();
            let color = if a.kind.passive() && a.quarry().is_none() {
                TEAL
            } else if a.kind.wild() {
                GOLD
            } else {
                RED
            };
            if let Some(q) = project(a.pos + Vec3::Y * (a.height() + 0.41)) {
                if aim > focus_score
                    && (focus || g.hands.ads > 0.62 || sighted || tagged || d < 26.)
                    && w.visible(cam.eye, a.head())
                {
                    focus_score = aim;
                    closest_focused = Some((i, q));
                }
                if let Group::Detail(id, 0) = a.group
                    && (run.active_job(id) || g.dungeon == Some(id) || d < 37.)
                    && (g.dungeon == Some(id) || !job(id).location.underground())
                {
                    c.disk(q, 13., alpha(INK, 0.86));
                    c.icon(Glyph::Skull, q, 10., GOLD);
                    bar(c, q - v(24., -16.), v(48., 4.), a.hp / a.max_hp(), RED);
                } else if tagged || sighted {
                    let size = if a.kind.boss() { 9. } else { 6. };
                    if focus && a.tagged <= 0. && !w.visible(cam.eye, a.head()) {
                        continue;
                    }
                    if a.investigate > 0. {
                        c.disk(q, 12., alpha(INK, 0.85));
                        c.center(q.x, q.y, "?", 20., GOLD);
                    } else if a.quarry().is_some() {
                        c.icon(Glyph::Horn, q, 10., ICE);
                    } else if a.kind.boss() {
                        c.icon(Glyph::Skull, q, 12., RED);
                    } else if a.rank == Rank::Elite {
                        c.diamond(q, 9., INK);
                        c.diamond(q, 6.5, color);
                        c.diamond(q, 3., INK);
                    } else {
                        if a.rank == Rank::Veteran {
                            c.rect(q.x - size, q.y - 7.5, size * 2., 2.5, color);
                        }
                        c.tri(q - v(size, 3.), q + v(size, -3.), q + v(0., size), color);
                    }
                    if a.hp < a.max_hp() && !a.kind.boss() && d < 73. {
                        bar(c, q - v(21., -10.), v(42., 4.5), a.hp / a.max_hp(), color);
                    }
                }
            }
        }
        for (r, s) in run.tithes.iter().enumerate() {
            if s.recovered {
                continue;
            }
            let d = cam.eye.distance(s.light());
            let selected = run.waypoint == Some(Waypoint::Tithe(r));
            if d > if focus {
                SIGHT_RANGE
            } else if selected {
                217.
            } else {
                96.
            } {
                continue;
            }
            if let Some(q) = project(s.light() + Vec3::Y * 1.42)
                && w.visible(cam.eye, s.light())
            {
                let color = if s.moving() { GOLD } else { TEAL };
                c.disk(q, 11.5, INK);
                c.icon(Glyph::Flame, q, 9.6, color);
                if s.moving() {
                    bar(c, q + v(-39., 15.), v(78., 5.), 1. - s.damage / TITHE_HP, color);
                }
                if d > 14. && (focus || d < 68.) {
                    let text = format!(
                        "{}   /   {}",
                        if s.moving() { "Tithe sled" } else { "Hearth flame" },
                        distance(d)
                    );
                    let width = c.width(&text, Face::Bold, 17., 0.) + 19.;
                    c.rect(q.x - width * 0.5, q.y - 38., width, 23., alpha(INK, 0.82));
                    c.center(q.x, q.y - 26., &text, 17., IVORY);
                }
            }
        }
        if let Some((id, q)) = closest_focused {
            let a = &g.actors[id];
            if (focus || a.tagged > 0. || g.hands.ads > 0.62)
                && focus_score > 0.989
                && (!a.kind.boss() || focus || g.warded(id))
            {
                let range = distance(a.pos.distance(cam.eye));
                let hostile = !a.kind.passive() && a.quarry().is_none();
                let text = if g.warded(id) {
                    format!("Soul ward   /   Close to {WARD_RANGE:.0} m   /   {range}")
                } else if hostile {
                    format!("{}   /   {}   /   {range}", a.name(), a.rank.name())
                } else {
                    format!("{}   /   {range}", a.name())
                };
                let extra = if hostile { 65. } else { 0. };
                let width = c.width(&text, Face::Bold, 17., 0.) + 22. + extra;
                let x = (q.x - width * 0.5).clamp(4., 1600. - width - 4.);
                let y = (q.y - 41.).max(12.);
                c.rect(x, y, width, 26., alpha(INK, 0.87));
                if hostile {
                    let tint = danger_tint(run, a.level);
                    c.bold(x + 10., y + 13., &format!("Lv {}", a.level), 17., tint);
                    c.rect(x + extra - 1., y + 6., 1., 14., alpha(tint, 0.7));
                }
                c.bold(x + extra + 11., y + 13., &text, 17., IVORY);
                if focus && !g.warded(id) {
                    bar(c, v(x, y + 26.), v(width, 3.), a.hp / a.max_hp(), if hostile { RED } else { GOLD });
                }
            }
        }
        if let Some(heart) = run.heart {
            let k = heart.hp / HEART_HP;
            let ink = if heart.remaining < 8. { RED } else { IVORY };
            let position = heart_pos(w);
            if let Some(q) = project(position + Vec3::Y * 1.62)
                && q.y > 187.
                && q.y < 729.
            {
                c.diamond(q, 13., INK);
                c.icon(Glyph::Pin, q, 11., GOLD);
            }
            c.rect(480., 84., 640., 84., alpha(INK, 0.83));
            c.title(800., 111., "Shatter the heart", 28., ink);
            c.center(
                800.,
                143.,
                &format!(
                    "Shoot it or use {} up close      /      {:.1}s until he rises",
                    b.name(Bind::Use),
                    heart.remaining
                ),
                20.,
                IVORY,
            );
            bar(c, v(480., 168.), v(640., 7.), k, RED);
        }
        if !focus {
            self.markers(c, w, g, cam);
            if run.opening.convoy() && settings.hints && g.hands.laser.is_none() {
                self.convoy_hints(c, g, b);
            }
            if seen > 0.02 && seen < 1. && g.combat <= 0. {
                c.icon(Glyph::Eye, CENTER - v(0., 106.), 18., GOLD);
                bar(c, CENTER - v(44., 81.), v(88., 3.), seen, GOLD);
            }
            if let Some(a) = g.nearest_boss.and_then(|i| g.actors.get(i))
                && a.alive()
            {
                c.fade(v(438., 80.), v(724., 63.), alpha(DARK, 0.6), alpha(INK, 0.), false);
                c.title(800., 104., &format!("{}    /    Lv {}", a.kind.name(), a.level), 26., IVORY);
                bar(c, v(517., 135.), v(566., 9.), a.hp / a.max_hp(), RED);
                for j in 1..3 {
                    c.rect(516. + j as f32 * 566. / 3., 132., 3., 14., GOLD);
                }
            }
            if let Some(i) = g.alarm_town {
                c.center(800., 115., &format!("Reinforcements in {:.1}s", g.alarm[i]), 23., RED);
                bar(c, v(673., 139.), v(254., 5.), g.alarm[i] / 7.2, RED);
            }
            if let Some(a) = &g.banner {
                let k = (a.time * 1.6).min(1.);
                let y = if g.nearest_boss.is_some() || g.alarm_town.is_some() || run.heart.is_some() {
                    231.
                } else {
                    155.
                };
                c.title(802., y + 2., &a.title, 40., alpha(INK, k));
                c.title(800., y, &a.title, 40., alpha(IVORY, k));
                c.center_label(801., y + 42., &b.explain(&a.line), 16., alpha(INK, k));
                c.center_label(800., y + 40., &b.explain(&a.line), 16., alpha(GOLD, k));
                c.divider(v(800., y + 68.), 296., alpha(FAINT, k));
            }
            if let Some(a) = &g.dialogue {
                c.rect(408., 645., 784., 102., alpha(INK, 0.9));
                c.rect(408., 645., 2., 102., GOLD);
                c.label(431., 667., &a.title.to_uppercase(), 15., GOLD);
                c.wrapped(431., 700., &b.explain(&a.line), 20., 734., IVORY);
            }
            let prompt = if g.exchange_bay(w).is_some() {
                Some((b.pool_button(), "Motor pool    /    Replace snowmobile".to_owned(), true))
            } else {
                g.prompt.map(|a| (b.name(Bind::Use), a.text(g, w), a.usable(g, w)))
            };
            if let Some((key, text, enabled)) = prompt
                && g.hands.laser.is_none()
            {
                let width = c.width(&text, Face::Bold, 21., 0.) + c.width(key, Face::Bold, 17., 0.) + 64.;
                let x = 800. - width * 0.5;
                let y = if g.dialogue.is_some() || self.touch && g.motion.mounted { 579. } else { 638. };
                c.rect(x, y - 22., width, 44., alpha(INK, 0.87));
                let k = c.key(x + 11., y, key, if enabled { GOLD } else { GREY });
                c.bold(x + 24. + k, y, &text, 21., if enabled { IVORY } else { SILVER });
            }
            if settings.hints
                && g.hands.laser.is_none()
                && run.seconds < 150.
                && g.combat <= 0.
                && g.dialogue.is_none()
                && !g.motion.mounted
                && g.site == Some(HOME)
            {
                let items = if self.touch {
                    [("Left", "Move"), ("Right", "Look"), ("Use", "Interact"), ("Pack", "Tools")]
                } else {
                    [(b.name(Bind::Use), "Interact"), ("K", "Skills"), ("M", "Atlas"), ("F1", "Field guide")]
                };
                let mut x = 545.;
                c.fade(v(488., 811.), v(328., 52.), alpha(INK, 0.), alpha(INK, 0.58), true);
                c.fade(v(816., 811.), v(303., 52.), alpha(INK, 0.58), alpha(INK, 0.), true);
                for (k, word) in items {
                    x += c.key(x, 837., k, IVORY) + 9.;
                    c.bold(x, 837., word, 17., SILVER);
                    x += c.width(word, Face::Bold, 17., 0.) + 28.;
                }
            }
            for (i, t) in g.toast.iter().rev().enumerate() {
                let y = if g.dialogue.is_some() || g.motion.mounted && !self.touch { 543. } else { 675. }
                    - i as f32 * 31.;
                let k = t.time.min(0.5) * 2.;
                if self.touch {
                    let message = b.explain(&t.text);
                    let width = c.width(&message, Face::Bold, 22., 0.) + 28.;
                    c.rect(800. - width * 0.5, y - 15., width, 30., alpha(INK, 0.77 * k));
                    c.center(800., y, &message, 22., alpha(IVORY, k));
                } else {
                    c.fade(v(1150., y - 15.), v(408., 30.), alpha(INK, 0.), alpha(INK, 0.68 * k), true);
                    c.right(1542., y, &b.explain(&t.text), 19., alpha(IVORY, k));
                }
            }
        }
        // An attack can start behind the player or below the scope. Only
        // show the warning while their feet are inside its actual lane.
        let p = g.run.pos.flat();
        let sleigh = g
            .processions
            .iter()
            .filter(|s| !s.struck && s.threatened(p))
            .map(|s| s.time_to(p))
            .min_by(f32::total_cmp);
        let danger = g
            .hazards
            .iter()
            .filter(|h| h.pos.flat().distance_squared(p) < h.radius * h.radius)
            .min_by(|a, b| a.remaining.total_cmp(&b.remaining));
        let powder = g
            .projectiles
            .iter()
            .filter(|b| {
                b.kind == Missile::Grenade
                    && b.life <= 1.15
                    && b.pos.distance_squared(g.run.pos + Vec3::Y) < b.radius * b.radius
            })
            .map(|b| b.life)
            .min_by(f32::total_cmp);
        let cast = g
            .active
            .iter()
            .map(|&id| &g.actors[id])
            .filter_map(|a| {
                let Kind::Revenant(b) = a.kind else { return None };
                if a.windup <= 0. || !a.alive() || a.ally_target.is_some() || !a.can_see {
                    return None;
                }
                let d = p - a.pos.flat();
                let lane = heading(a.yaw);
                let (label, tint) = match b {
                    _ if a.charge_attack() && d.dot(lane) > 3. && lane.perp_dot(d).abs() < 2.9 => {
                        ("CHARGE    /    SIDESTEP", RED)
                    }
                    Biome::Glassfall if lane.perp_dot(d).abs() < 0.85 => ("PRISM EYE    /    SIDESTEP", ICE),
                    Biome::Marrow if d.length_squared() < 26. * 26. => ("BONE LEECH    /    TAKE COVER", RED),
                    _ => return None,
                };
                Some((a.windup, (label, a.windup / b.foe().windup, tint)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let warning = if let Some(t) = sleigh {
            Some(("BLACK SLEIGH    /    SIDESTEP", t / 2.44, RED))
        } else if let Some(t) = powder {
            Some(("POWDER    /    MOVE AWAY", t / 1.15, RED))
        } else if let Some(h) = danger {
            let (name, color) = match h.element {
                Element::Ice => ("FRACTURING ICE    /    MOVE", ICE),
                Element::Fire => ("FALLING FIRE    /    MOVE", RED),
                Element::Spores => ("SPORES    /    MOVE", 0xc1ec66ff),
            };
            Some((name, h.remaining / h.duration, color))
        } else if let Some(id) = g.nearest_boss
            && g.actors[id].kind == Kind::Huntsman
            && g.actors[id].windup > 0.
            && g.actors[id].pos.flat().distance_squared(p) > 5. * 5.
        {
            Some(("ANTLER CHARGE    /    DODGE", g.actors[id].windup / 0.76, RED))
        } else {
            cast.map(|(_, warning)| warning)
        };
        if let Some((name, remain, color)) = warning {
            let y = if g.banner.is_some() && !focus { 288. } else { 165. };
            c.rect(623., y, 354., 42., alpha(INK, 0.85));
            c.center_label(800., y + 20., name, 16., color);
            bar(c, v(623., y + 39.), v(354., 3.), remain.clamp(0., 1.), color);
        }
        if g.hurt > 0.08 {
            let d = heading(g.last_damage - run.yaw);
            let p = CENTER + d * 136.;
            c.tri(
                p + d * 17.,
                p - d * 3. + d.perp() * 18.,
                p - d * 3. - d.perp() * 18.,
                alpha(RED, g.hurt * 3.6),
            );
        }
        if let Some(beam) = g.hands.laser {
            let point = project(beam.point).unwrap_or(CENTER);
            self.laser_reticle(c, b, beam, point, beam.point.distance(cam.eye));
        } else if let Some(bike) = run.machine()
            && bike.tier.gun().is_some()
        {
            let col = if bike.overheated {
                RED
            } else if bike.heat > 0.72 {
                GOLD
            } else {
                ICE
            };
            c.ring(CENTER, 14. + g.hands.kick * 6., 3.5, alpha(INK, 0.88));
            c.ring(CENTER, 14. + g.hands.kick * 6., 1.6, col);
            c.disk(CENTER, 3.4, INK);
            c.disk(CENTER, 2., col);
            if bike.overheated {
                c.center(800., 508., "Cooling", 19., GOLD);
            }
        } else if !focus && !g.motion.mounted && !g.motion.gliding && g.hands.ads < 0.73 {
            let r = 6. + g.hands.kick * 12. + g.motion.sway * 3. + run.gun().cone(g.hands.ads) * 56.;
            for j in 0..4 {
                let d = heading(j as f32 * PI * 0.5);
                c.line(CENTER + d * (r - 0.8), CENTER + d * (r + 7.4), 3.3, alpha(INK, 0.87));
                c.line(CENTER + d * r, CENTER + d * (r + 6.7), 1.54, IVORY);
            }
            c.disk(CENTER, 1.8, IVORY);
        }
        if g.deflected > 0. && !g.fatal {
            c.icon(Glyph::Shield, CENTER + v(0., 36.), 11., ICE);
        } else if g.hit > 0. {
            let color = if g.fatal {
                RED
            } else if g.headshot {
                GOLD
            } else {
                IVORY
            };
            for i in 0..4 {
                let d = heading(i as f32 * PI * 0.5 + PI * 0.25);
                c.line(CENTER + d * 7., CENTER + d * 17., 2.51, alpha(color, g.hit * 11.));
            }
        }
        if run.hp < run.max_hp() * 0.32
            && run.kits > 0
            && g.hands.heal <= 0.
            && g.prompt.is_none()
            && g.hands.laser.is_none()
        {
            let k = c.key(722., 569., b.name(Bind::Heal), RED);
            c.bold(736. + k, 569., "Use medkit", 19., IVORY);
        }
    }
    /// Also used to align the direct touch target with the rendered row.
    pub(crate) fn power_row(&self, g: &Game) -> Option<f32> {
        if (g.motion.mounted || g.motion.gliding) && g.run.power.cooldown == 0. {
            None
        } else if g.dungeon.is_some() && g.run.squad.is_none() && g.run.beacon_cooldown <= 0. {
            Some(167.)
        } else {
            Some(212.)
        }
    }
    fn class_status(&self, c: &mut Canvas, b: &Bindings, g: &Game) {
        let r = &g.run;
        let class = r.class();
        let gain = &g.gain;
        let y = if self.touch { 0.18 * c.screen.y } else { 51. };
        let highlight = if gain.remaining > 0. && gain.levels > 0 { TEAL } else { GOLD };
        c.fade(v(1219., y - 23.), v(349., 85.), alpha(INK, 0.), alpha(INK, 0.76), true);
        c.icon(super::classes::insignia(class), v(1303., y), 13., highlight);
        c.label(1329., y, &class.name().to_uppercase(), 17., IVORY);
        c.right(1540., y, &format!("Lv {}", r.level()), 22., highlight);
        bar(c, v(1291., y + 22.), v(249., 4.), r.progress(), highlight);
        c.right(1540., y + 44., &format!("{}  /  {XP_PER_LEVEL} XP", r.xp % XP_PER_LEVEL), 17., SILVER);
        if gain.remaining > 0. {
            c.bold(
                1292.,
                y + 44.,
                &format!("+{} XP", gain.amount),
                19.,
                alpha(highlight, gain.remaining.min(1.)),
            );
            if gain.levels > 0 && !self.touch {
                let old = Growth::at(r.level() - gain.levels);
                let now = r.growth();
                let k = gain.remaining.min(1.);
                let damage = (now.gunnery - old.gunnery) * 100.;
                let hp = super::classes::extra_hp(now.health - old.health);
                let guard = (now.protection - old.protection) * 100.;
                let delta = if guard >= 0.1 {
                    format!("+{damage:.1}% gunnery    /    {hp} HP    /    +{guard:.1}% protection")
                } else if guard >= 0.013 {
                    format!("+{damage:.2}% gunnery    /    {hp} HP    /    +{guard:.2}% protection")
                } else {
                    format!("Level {}    /    Training improved", r.level())
                };
                let x = 1527. - c.width(&delta, Face::Bold, 17., 0.);
                c.fade(
                    v(x - 64., y + 66.),
                    v(1568. - x + 64., 43.),
                    alpha(INK, 0.),
                    alpha(INK, 0.84 * k),
                    true,
                );
                c.rect(1538., y + 68., 2., 39., alpha(TEAL, k));
                c.bold(x, y + 87., &delta, 17., alpha(TEAL, k));
            }
        } else if r.points() > 0 {
            let text = if self.touch {
                format!("Pack   /   {} SP", r.points())
            } else {
                format!("K   /   {} SP", r.points())
            };
            c.bold(1292., y + 44., &text, 17., GOLD);
        } else {
            c.text(
                1292.,
                y + 44.,
                if self.touch { "Pack   /   Skills" } else { "K   /   Skills" },
                17.,
                SILVER,
            );
        }
        let p = r.power;
        let Some(y) = self.power_row(g) else { return };
        let (col, left, fraction) = if p.active > 0. {
            (TEAL, p.active, p.active / class.duration(r.level()))
        } else if p.cooldown > 0. {
            (SILVER, p.cooldown, 1. - p.cooldown / class.cooldown(r.level()))
        } else {
            (GOLD, 0., 1.)
        };
        c.fade(
            v(31., y - 19.),
            v(338., 39.),
            alpha(INK, 0.77),
            alpha(INK, if left > 0. { 0.49 } else { 0. }),
            true,
        );
        c.icon(super::classes::insignia(class), v(56., y), 12., col);
        let width = c.key(80., y, b.name(Bind::Ability), col);
        c.bold(91. + width, y, class.ability(), 19., if left == 0. { IVORY } else { col });
        if left > 0. {
            c.right(
                354.,
                y,
                &format!("{}  {:.0}s", if p.active > 0. { "Active" } else { "Wait" }, left.ceil()),
                18.,
                col,
            );
            bar(c, v(31., y + 19.), v(338., 3.), fraction.clamp(0., 1.), col);
        }
    }
    fn support_status(&self, c: &mut Canvas, b: &Bindings, g: &Game) {
        let y = 167.;
        let cooldown = g.run.beacon_cooldown;
        let (status, left, fraction, color) = if let Some(team) = &g.run.squad {
            let status = match team.phase() {
                Phase::Inbound => "Inbound",
                Phase::Covering => "Covering",
                Phase::Leaving => "Leaving",
            };
            (status, team.remaining(), team.progress(), TEAL)
        } else if cooldown > 0. {
            ("Cooldown", cooldown, 1. - cooldown / BEACON_COOLDOWN, GOLD)
        } else {
            if g.motion.mounted || g.motion.gliding || g.dungeon.is_some() {
                return;
            }
            c.fade(v(31., y - 19.), v(319., 39.), alpha(INK, 0.72), alpha(INK, 0.), true);
            c.icon(Glyph::Frostguard, v(56., y - 1.), 12., TEAL);
            if self.touch {
                c.bold(79., y, "Pack   /   Beacon", 21., IVORY);
            } else {
                let width = c.key(80., y, b.name(Bind::Beacon), TEAL);
                c.bold(91. + width, y, "Laser beacon", 19., IVORY);
            }
            return;
        };
        let seconds = left.ceil() as u32;
        let time = format!("{}:{:02}", seconds / 60, seconds % 60);
        c.fade(v(31., y - 19.), v(338., 39.), alpha(INK, 0.87), alpha(INK, 0.44), true);
        c.icon(Glyph::Frostguard, v(56., y - 1.), 12., color);
        c.bold(79., y, "Frostguard", 21., color);
        c.text(194., y, status, 19., SILVER);
        c.right(354., y, &time, 21., IVORY);
        bar(c, v(31., y + 19.), v(338., 3.), fraction, color);
    }

    fn laser_reticle(&self, c: &mut Canvas, b: &Bindings, beam: Laser, p: Vec2, range: f32) {
        let valid = beam.landing.is_ok();
        let col = if valid { TEAL } else { RED };
        for i in 0..4 {
            let dir = heading(i as f32 * PI * 0.5 + PI * 0.25);
            let corner = p + dir * 25.;
            for axis in [Vec2::X, Vec2::Y] {
                let end = corner - axis * dir.dot(axis) * 17.;
                c.line(corner, end, 5., alpha(INK, 0.91));
                c.line(corner, end, 2.5, col);
            }
            if !valid {
                c.line(p, p + dir * 10., 4., INK);
                c.line(p, p + dir * 10., 2.1, col);
            }
        }
        if valid {
            c.ring(p, 7.1, 2., INK);
            c.disk(p, 3., IVORY);
        }
        let text = match beam.landing {
            Ok(_) => format!("FROSTGUARD    /    {:.0} m", range),
            Err(reason) => reason.to_owned(),
        };
        let fire = if self.touch { "Fire" } else { "Left click" };
        let cancel = if self.touch { "Pack / Beacon" } else { b.name(Bind::Beacon) };
        let action = if valid {
            format!("{fire} to call     /     {cancel} to cancel")
        } else {
            format!("{cancel} to cancel")
        };
        let width =
            40. + c.width(&action, Face::Bold, 19., 0.).max(c.width(&text, Face::Bold, 22., 0.)).max(274.);
        let left = 800. - width * 0.5;
        c.rect(left, 519., width, 68., alpha(INK, 0.86));
        c.rect(left, 519., 3., 68., col);
        c.center(800., 540., &text, 22., col);
        c.center(800., 567., &action, 19., if valid { IVORY } else { SILVER });
    }
    fn compass(&self, c: &mut Canvas, w: &World, g: &Game) {
        let yaw = g.run.yaw;
        let pos = g.run.pos.flat();
        let dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
        for j in 0..72 {
            let a = wrap(j as f32 * TAU / 72. - yaw);
            if a.abs() > 1.24 {
                continue;
            }
            let x = 800. + a * 259.;
            let opacity = 1. - smooth(0.79, 1.24, a.abs());
            if j % 9 == 0 {
                c.center(x, 43., dirs[j / 9], if j % 18 == 0 { 22. } else { 16. }, alpha(IVORY, opacity));
            } else {
                c.rect(x, 45., 1.31, if j % 3 == 0 { 8. } else { 4. }, alpha(SILVER, opacity * 0.86));
            }
        }
        c.tri(v(794., 18.), v(806., 18.), v(800., 28.), GOLD);
        c.fade(v(489., 59.), v(311., 1.14), alpha(SILVER, 0.), alpha(SILVER, 0.68), true);
        c.fade(v(800., 59.), v(311., 1.14), alpha(SILVER, 0.68), alpha(SILVER, 0.), true);
        for (i, s) in SITES.iter().enumerate() {
            if s.pos.distance(pos) > 1150. || s.pos == g.run.target() {
                continue;
            }
            let a = wrap(bearing(s.pos - pos) - yaw);
            if a.abs() <= 1.17 {
                c.diamond(v(800. + a * 259., 59.), 4.8, site_color(g, i));
            }
        }
        if let Some(site) = g.site
            && let Some((id, pt)) = w.alarm(site)
            && !g.run.used.contains(&id)
            && !g.run.free[site]
        {
            let a = wrap(bearing(pt.pos.flat() - pos) - yaw);
            if a.abs() <= 1.17 {
                c.icon(Glyph::Alarm, v(800. + a * 259., 74.), 8., RED);
            }
        }
        let delta = g.field_target(w) - pos;
        if delta.length() > if g.run.guiding_opening() { 1.6 } else { 8. } {
            let a = wrap(bearing(delta) - yaw);
            let x = 800. + a.clamp(-1.22, 1.22) * 259.;
            c.diamond(v(x, 59.), 11., INK);
            c.icon(Glyph::Pin, v(x, 59.), 9., GOLD);
            if g.run.guiding_opening() && a.abs() > 1.22 {
                // Several first orders send the player back the way they
                // came. Show which way to turn at the edge of the compass.
                let side = a.signum();
                let tip = v(x + side * 28., 59.);
                for y in [-6., 6.] {
                    c.line(tip - v(side * 8., y), tip, 3., GOLD);
                }
            }
        }
    }
    fn objective(&self, c: &mut Canvas, b: &Bindings, g: &Game, w: &World) {
        let r = &g.run;
        let here = g.site.filter(|&i| !r.free[i]);
        let track = here.unwrap_or(r.objective());
        let s = SITES[track];
        let delta = g.field_target(w) - r.pos.flat();
        let local_job = g.local_job(w);
        let (line, name, detail, color) = if r.heart.is_some() {
            (
                "THE LAST BELL",
                "King's heart",
                format!("{}    /    Crown of Midnight", distance(delta.length())),
                GOLD,
            )
        } else if r.guiding_opening() && local_job.is_none() {
            let detail = if let Some(warning) = r.convoy_warning() {
                warning.to_owned()
            } else if let Opening::Ambush { fallen } = r.opening {
                format!("Repel the ambush    /    {} of {} down", fallen.count_ones(), ALL_RAIDERS.count_ones())
            } else {
                format!("{}    /    {}", distance(delta.length()), r.order_goal())
            };
            let stage = if r.opening.convoy() { "PROLOGUE" } else { "LAST HEARTH    /    FIRST ORDERS" };
            (
                stage,
                r.opening.title(),
                detail,
                if matches!(r.opening, Opening::Ambush { .. }) { RED } else { GOLD },
            )
        } else if let Some(i) = here {
            if !r.open(i) {
                let text = if i == CITADEL {
                    format!("{} / 4 wardens slain", r.seals())
                } else {
                    format!("{} / 3 towns liberated", r.town_count(s.region))
                };
                ("SEALED", s.name, text, RED)
            } else if let Some(boss) = s.boss() {
                (if i == CITADEL { "SLAY THE LICH" } else { "SLAY THE WARDEN" }, boss, s.name.into(), RED)
            } else {
                let n = g.remaining(i);
                (
                    "LIBERATE",
                    s.name,
                    if n == 1 {
                        "1 defender remains".into()
                    } else if n > 0 {
                        format!("{n} defenders remain")
                    } else {
                        if r.on_orders() {
                            "Finish First Orders in Last Hearth".into()
                        } else {
                            format!("Sever the soul bell   /   {}", b.name(Bind::Use))
                        }
                    },
                    if n > 0 { RED } else { GOLD },
                )
            }
        } else if let Some(id) = local_job {
            let done = r.job_done(w, id);
            let goal = if done { "Exit to the snow".to_string() } else { r.job_goal(w, id) };
            (
                if job(id).location.underground() { "DUNGEON" } else { "OPEN AIR" },
                job(id).place,
                format!("{}    /    {goal}", distance(delta.length())),
                if done { TEAL } else { GOLD },
            )
        } else if r.waypoint == Some(Waypoint::ColdStart) {
            (
                "TRANSPORT QUEST",
                "Cold Start",
                format!("{}    /    {}", distance(delta.length()), r.cold_start.goal()),
                if r.cold_start == ColdStart::Recovered { TEAL } else { GOLD },
            )
        } else if let Some(n) = r.tracking().or_else(|| g.local_quest(w)) {
            let state = r.quest_state(w, n);
            let title = match state {
                QuestState::Return => "RETURN FOR PAYMENT",
                QuestState::Offer => "NEW TOWN QUEST",
                _ => "TOWN QUEST",
            };
            (
                title,
                r.quest_title(n),
                format!("{}    /    {}", distance(delta.length()), r.quest_goal(w, n)),
                if state == QuestState::Return { TEAL } else { GOLD },
            )
        } else if let Some(Waypoint::Location(id)) = r.waypoint {
            let deep = job(id).location.underground();
            (
                if deep { "DUNGEON" } else { "OPEN AIR" },
                job(id).place,
                format!("{}    /    {}", distance(delta.length()), job(id).title),
                ICE,
            )
        } else if let Some(j) =
            r.tithes.iter().position(|s| !s.recovered && s.pos.distance(r.pos) < 90.).or(match r.waypoint {
                Some(Waypoint::Tithe(j)) => Some(j),
                _ => None,
            })
        {
            let sled = r.tithes[j];
            let hint = if sled.moving() {
                format!("{}    /    Shoot the lantern", distance(sled.pos.distance(r.pos)))
            } else if sled.remaining() != 0 {
                format!("Kill the escort    /    {} remain", sled.remaining())
            } else {
                format!("{}    /    {} to reclaim", distance(sled.pos.distance(r.pos)), b.name(Bind::Use))
            };
            ("TITHE SLED", FLAMES[j], hint, GOLD)
        } else if let Some(Waypoint::Shop(site, _)) = r.waypoint {
            ("GUNS AND ARMOUR", SITES[site].name, format!("{}    /    Shop", distance(delta.length())), GOLD)
        } else if let Some(Waypoint::Snowmobile(site, _)) = r.waypoint {
            let (title, action) = if r.driving_from(w, site) {
                ("MOTOR POOL", format!("Stop and press {}", b.pool_button()))
            } else {
                ("SNOWMOBILE", format!("{} to interact", b.name(Bind::Use)))
            };
            (title, SITES[site].name, format!("{}    /    {action}", distance(delta.length())), ICE)
        } else if let Some(Waypoint::Hunt(id, _)) = r.waypoint {
            (
                "THE OLD HUNT",
                LEGENDS[id].name,
                format!("{}    /    {}", distance(delta.length()), r.hunts[id].action(id)),
                ICE,
            )
        } else {
            let tag = if matches!(r.waypoint, Some(Waypoint::Rescue(..))) {
                "RESCUE SCOUT"
            } else if r.waypoint.is_some() {
                "WAYPOINT"
            } else if r.free[CITADEL] {
                "THE POLE IS FREE"
            } else if track == CITADEL {
                "SLAY THE HOLLOW KING"
            } else if s.kind == SiteKind::Keep {
                "HUNT THE WARDEN"
            } else {
                "LIBERATE"
            };
            let goal = match r.waypoint {
                Some(Waypoint::Site(i)) => Some(i),
                None => Some(track),
                _ => None,
            };
            let mut info = format!("{}    /    {} of 4 seals", distance(delta.length()), r.seals());
            let mut tint = GOLD;
            if let Some(i) = goal
                && !r.free[i]
            {
                let challenge = SITES[i].challenge(r.veteran);
                info.push_str(&format!("    /    Lv {challenge}"));
                if challenge >= r.level() + DANGEROUS_GAP {
                    tint = RED;
                }
            }
            (tag, r.target_name(), info, tint)
        };
        c.fade(v(21., 24.), v(425., 121.), alpha(INK, 0.71), alpha(INK, 0.), true);
        let icon = if r.guiding_opening() && local_job.is_none() {
            Glyph::Quill
        } else if here.is_some() {
            site_icon(s.kind)
        } else if let Some(id) = local_job {
            quests::place_icon(job(id).location)
        } else if r.waypoint == Some(Waypoint::ColdStart)
            || r.tracking().is_some()
            || g.local_quest(w).is_some()
        {
            Glyph::Quill
        } else if let Some(Waypoint::Location(id)) = r.waypoint {
            quests::place_icon(job(id).location)
        } else if matches!(r.waypoint, Some(Waypoint::Snowmobile(..))) {
            Glyph::Snowmobile
        } else {
            Glyph::Star
        };
        c.icon(icon, v(58., 58.), 19., color);
        c.label(91., 51., line, 15., color);
        c.heading(89., 84., name, if name.len() > 19 { 22. } else { 27. }, IVORY);
        c.text(91., 118., &detail, 19., SILVER);
    }
    fn markers(&self, c: &mut Canvas, w: &World, g: &Game, cam: Camera) {
        let p = g.run.pos.flat();
        let (size, shift) = (c.screen, c.origin);
        let xy = |q: Vec3| cam.on_screen(q).map(|n| n * size - shift);
        for bait in &g.baits {
            if bait.pos.distance(cam.eye) < 70.
                && let Some(q) = xy(bait.pos + Vec3::Y * 0.64)
            {
                c.icon(Glyph::Horn, q, 10., if bait.taken { RED } else { GOLD });
            }
        }
        for (id, stage) in g.run.hunts.iter().copied().enumerate() {
            if let Some(pos) = stage.target(w, id)
                && pos.distance(p) < 22.
                && !matches!(stage,HuntStage::Beast{hp,..} if hp>0.)
                && let Some(q) = xy(w.ground(pos) + Vec3::Y * 1.56)
            {
                c.disk(q, 13., alpha(INK, 0.65));
                c.icon(Glyph::Horn, q, 10., ICE);
            }
        }
        if g.run.opening != Opening::Stationed {
            self.opening_markers(c, w, g, cam);
        }
        let target = g.field_target(w);
        let tq = w.ground(target);
        let d = target.distance(p);
        let mut pin = None;
        let mut place_marked = false;
        for i in 0..LOCATIONS {
            let loc = job(i).location;
            let inside = g.dungeon == Some(i);
            if g.dungeon.is_some() && !inside {
                continue;
            }
            let delta = loc.entrance.distance(p);
            if !inside && !(7. ..=109.).contains(&delta) {
                continue;
            }
            let at = if inside && loc.local(p).y > STAIR { loc.at(0., STAIR) } else { loc.entrance };
            let height = if inside {
                2.72
            } else if loc.underground() {
                9.33
            } else {
                5.3
            };
            let color = if inside || g.run.job_done(w, i) {
                TEAL
            } else if g.run.active_job(i) {
                GOLD
            } else {
                ICE
            };
            if let Some(q) = xy(w.ground(at) + Vec3::Y * height)
                && (135. ..1465.).contains(&q.x)
                && (137. ..729.).contains(&q.y)
                && q.distance(CENTER) > 34.
            {
                let text = if inside { "Exit" } else { job(i).place };
                let width = c.width(text, Face::Bold, 18., 0.) + 53.;
                let x = q.x - width * 0.5;
                c.rect(x, q.y - 15., width, 30., alpha(INK, 0.86));
                c.icon(quests::place_icon(loc), v(x + 19., q.y), 10., color);
                c.bold(x + 39., q.y, text, 18., color);
                place_marked |= target.distance(loc.entrance) < 12.;
            }
        }
        if d > 22.
            && !(g.run.guiding_opening() && !g.run.opening.convoy() && !g.run.opening.rune_ready() && d < 56.)
            && g.dungeon.is_none()
            && !place_marked
            && !(d < 95. && matches!(g.run.waypoint, Some(Waypoint::Shop(..))))
            && !(d < 75. && matches!(g.run.waypoint, Some(Waypoint::Snowmobile(..))))
            && !(d < 110. && matches!(g.run.waypoint, Some(Waypoint::Tithe(_))))
            && g.combat <= 0.
            && g.hands.throw <= 0.
            && let Some(q) = xy(tq + Vec3::Y * 5.)
        {
            let x = q.x;
            let y = q.y.clamp(253., 632.);
            if x > 71. && x < 1530. {
                let p = v(x, y);
                c.diamond(p, 13., alpha(INK, 0.71));
                c.icon(Glyph::Pin, p, 12., GOLD);
                let label = distance(d);
                let half = (c.width(&label, Face::Bold, 18., 0.) * 0.5).ceil() + 5.;
                let dark = alpha(INK, 0.74);
                c.rect(x - half, y + 15., half * 2., 24., dark);
                c.fade(v(x - half - 8., y + 15.), v(8., 24.), alpha(INK, 0.), dark, true);
                c.fade(v(x + half, y + 15.), v(8., 24.), dark, alpha(INK, 0.), true);
                c.center(x, y + 27., &label, 18., IVORY);
                pin = Some((p, half));
            }
        }
        if g.run.opening.convoy() {
            return;
        }
        let quill = if g.run.guiding_opening() && !g.run.opening.rune_ready() {
            xy(tq + Vec3::Y * 2.08)
        } else {
            g.site.and_then(town_number).and_then(|n| {
                let index = w.speaker(n, g.run.quests[n].stage);
                g.run.giver(w, index)?;
                xy(w.ground(w.allies[index].pos) + Vec3::Y * 2.08)
            })
        };
        let clear_of_speaker = |pos: Vec2| {
            quill.is_none_or(|q| (pos.x - q.x).abs() > 134. || !(-65. ..36.).contains(&(pos.y - q.y)))
        };
        if g.run.cold_start == ColdStart::Searching {
            let at = w.ground(g.run.cold_start.target());
            if cam.eye.distance(at) < 23.
                && let Some(q) = xy(at + Vec3::Y * 1.34)
            {
                c.disk(q, 15., alpha(INK, 0.87));
                c.icon(Glyph::Bolt, q, 10., GOLD);
                c.center(q.x, q.y - 28., "Starter", 18., IVORY);
            }
        }
        for (id, pos, _) in g.run.motor_pool_markers(w) {
            let d = cam.eye.distance(pos);
            if g.dungeon.is_none()
                && (!g.run.guiding_opening() || g.run.opening.rune_ready())
                && (!g.motion.mounted || g.run.snowmobiles[id] == Snowmobile::Riding)
                && (3.5..76.).contains(&d)
                && let Some(q) = xy(pos + Vec3::Y * 2.51)
                && clear_of_speaker(q)
                && (135. ..1465.).contains(&q.x)
                && (162. ..760.).contains(&q.y)
                && q.distance(CENTER) > 24.
            {
                c.disk(q, 15., alpha(INK, 0.89));
                let open = g.run.free[w.motor_pools[id].site];
                let unlocked = g.run.cold_start.complete();
                c.icon(
                    Glyph::Snowmobile,
                    q,
                    11.,
                    if !open {
                        GREY
                    } else if unlocked {
                        ICE
                    } else {
                        GOLD
                    },
                );
                if d < 14. && g.combat <= 0. {
                    let label = if !open {
                        "Closed"
                    } else if !g.run.opening.rune_ready() {
                        "Locked"
                    } else if !unlocked {
                        "Cold Start"
                    } else if !matches!(g.run.snowmobiles[id], Snowmobile::Parked { .. }) {
                        "Motor pool"
                    } else {
                        g.run.fleet[id].tier.specs().name
                    };
                    c.center(q.x + 1., q.y - 26., label, 17., INK);
                    c.center(q.x, q.y - 27., label, 17., IVORY);
                }
            }
        }
        for stall in &w.shops {
            let d = stall.counter().flat().distance(p);
            // On phones the weapon switch and sight controls sit over
            // the top of Ivar's stall when looking out from spawn.
            let height = if self.touch { 3.1 } else { 3.78 };
            if g.run.free[stall.site]
                && (3.4..95.).contains(&d)
                && let Some(q) = xy(stall.pos + Vec3::Y * height)
                && clear_of_speaker(q)
                && (130.0..1470.).contains(&q.x)
                && (145.0..762.).contains(&q.y)
            {
                let text = format!("Shop    /    {}", distance(d));
                let width = c.width(&text, Face::Bold, 18., 0.) + 53.;
                let x = q.x - width * 0.5;
                c.rect(x, q.y - 15., width, 30., alpha(INK, 0.87));
                c.icon(Glyph::Shop, v(x + 19., q.y), 10., GOLD);
                c.bold(x + 39., q.y, &text, 18., IVORY);
            }
        }
        for &id in &g.markers {
            if g.run.used.contains(&id) {
                continue;
            }
            let pt = w.points[id];
            if matches!(g.run.opening, Opening::Broth | Opening::Supplies)
                && g.run.opening_target() == pt.pos.flat()
            {
                continue;
            }
            let d = pt.pos.distance(cam.eye);
            let (icon, color, h, range) = match pt.kind {
                PointKind::Quest(j) => (
                    quests::objective_icon(job(j).kind),
                    GOLD,
                    if job(j).kind == Errand::Rescue { 3.2 } else { 2.41 },
                    63.,
                ),
                PointKind::Alarm(i) if !g.run.free[i] => (Glyph::Alarm, RED, 5.42, 84.),
                PointKind::Prisoner(_) => (Glyph::Ranger, GOLD, 3.78, 103.),
                PointKind::Ladder => (Glyph::Eye, TEAL, 3.91, 75.),
                PointKind::Seal(i) if !g.run.free[i] && g.run.open(i) && g.remaining(i) == 0 => {
                    (Glyph::Pin, GOLD, 3.96, 55.)
                }
                PointKind::Herb => (Glyph::Herb, TEAL, 1.23, if g.run.has(Skill::Tracker) { 90. } else { 9. }),
                PointKind::Relic => {
                    (Glyph::Star, TEAL, 2.74, if g.run.has(Skill::Tracker) { 90. } else { 29. })
                }
                PointKind::Cache if w.letters.contains(&id) => (Glyph::Letter, GOLD, 1.43, 24.),
                PointKind::Cache => (Glyph::Cache, GOLD, 1.37, 16.),
                PointKind::Fire => (Glyph::Camp, GOLD, 2.8, 15.),
                _ => continue,
            };
            if d > range || d < 1.91 {
                continue;
            }
            let pos = pt.pos + Vec3::Y * h;
            if let Some(q) = xy(pos)
                && q.distance(CENTER) > 21.
                && q.y > 136.
                && q.y < 790.
                && !pin.is_some_and(|(p, half)| {
                    (p.x - q.x).abs() < half + 14. && (-26.0..53.).contains(&(q.y - p.y))
                })
            {
                c.disk(q, 13., alpha(INK, 0.68));
                c.icon(icon, q, 9.1, color);
            }
        }
        if let Some(team) = &g.run.squad {
            let mut badge = |pos: Vec3, condition: f32| {
                if let Some(q) = xy(pos)
                    && q.distance(CENTER) > 28.
                    && (150.0..786.).contains(&q.y)
                    && pos.distance_squared(cam.eye) < 250. * 250.
                {
                    let col = if condition > 0. { TEAL } else { GOLD };
                    c.disk(q, 10., alpha(INK, 0.78));
                    c.icon(Glyph::Frostguard, q, 8., col);
                    if condition < 1. {
                        bar(c, q + v(-14., 13.), v(28., 3.), condition, col);
                    }
                }
            };
            if team.phase() == Phase::Covering {
                for guard in &team.guards {
                    badge(guard.post + Vec3::Y * 2.03, guard.condition());
                }
            } else {
                badge(w.ground(team.vehicle()) + Vec3::Y * 2.58, 1.);
            }
        }
        if let Some(a) = &g.scout
            && a.visible()
            && let Some(q) = xy(a.pos + Vec3::Y * if a.down() { 1.1 } else { 2.02 })
            && q.distance(CENTER) > 29.
            && q.y > 133.
            && q.y < 799.
        {
            c.disk(q, 11., alpha(INK, 0.81));
            if a.down() {
                c.icon(Glyph::Cross, q, 7., RED);
            } else {
                c.icon(Glyph::Ranger, q, 8., TEAL);
            }
        }
        for (n, &pos) in w.shelters.iter().enumerate() {
            if pos.distance_squared(cam.eye) < 11. * 11.
                && let Some(id) = g.returned(w, n)
                && let Some(q) = xy(pos + Vec3::Y * 2.14)
            {
                c.diamond(q, 5.7, TEAL);
                c.center(q.x + 1., q.y - 19., job(id).target, 18., INK);
                c.center(q.x, q.y - 20., job(id).target, 18., TEAL);
            }
        }
        for (i, ally) in w.allies.iter().enumerate() {
            let speaker =
                g.run.giver(w, i).map(|n| g.run.quest_state(w, n) == QuestState::Return).or_else(|| {
                    (g.run.opening.speaker(ally)
                        || ally.site == HOME
                            && g.run.opening.rune_ready()
                            && !g.run.cold_start.complete()
                            && i == w.machinist())
                    .then_some(g.run.cold_start == ColdStart::Recovered)
                });
            if !g.run.free[ally.site] || p.distance(ally.pos) > if speaker.is_some() { 73. } else { 18. } {
                continue;
            }
            if let Some(q) = xy(w.ground(ally.pos) + Vec3::Y * 2.08) {
                if speaker.is_none() && !clear_of_speaker(q) {
                    continue;
                }
                if let Some(ready) = speaker {
                    let color = if ready { TEAL } else { GOLD };
                    c.disk(q, 16., alpha(INK, 0.86));
                    c.ring(q, 16., 1.2, color);
                    c.icon(Glyph::Quill, q, 10.5, color);
                } else {
                    c.diamond(q, 5.7, TEAL);
                }
                if speaker.is_some() || p.distance(ally.pos) < 6. || i == 0 && g.run.seconds < 60. {
                    let name = if ally.site == HOME && speaker.is_some() && i == w.machinist() {
                        "Rune    /    Cold Start"
                    } else {
                        ally.given_name()
                    };
                    let y = q.y - if speaker.is_some() { 31. } else { 20. };
                    c.center(q.x + 1., y + 1., name, 18., INK);
                    c.center(q.x, y, name, 18., IVORY);
                }
            }
        }
    }
    fn status(&self, c: &mut Canvas, w: &World, g: &Game, b: &Bindings) {
        let r = &g.run;
        let p = r.pos.flat();
        let radar = v(130., 765.);
        let range = if g.dungeon.is_some() {
            51.
        } else if g.motion.mounted || g.motion.gliding {
            265.
        } else {
            103.
        };
        let origin = g.dungeon.map_or(p, |id| job(id).location.at(0., 45.));
        let at = |q: Vec2| radar + (q - origin) * 82. / range;
        let player = at(p);
        let target = g.field_target(w);
        let mut pin_color = GOLD;
        c.disk(radar, 90., alpha(INK, 0.83));
        if let Some(id) = g.dungeon {
            let loc = job(id).location;
            c.disk(radar, 82., DARK);
            for (x, z, t) in loc.rooms() {
                let q = at(loc.room(x, z));
                if t != b'#' {
                    c.rect(q.x - 8.1, q.y - 8.1, 16.2, 16.2, 0x43545cff);
                    if t == b'+' {
                        c.rect(q.x - 3., q.y - 2., 6., 4., INK);
                    }
                }
            }
            c.line(at(loc.entrance), at(loc.room(2, 0)), 9., 0x43545cff);
            if r.job_done(w, id) {
                pin_color = TEAL;
            }
            for pair in loc.route(p, target).windows(2) {
                c.line(at(pair[0]), at(pair[1]), 2., alpha(pin_color, 0.83));
            }
            c.disk(at(loc.entrance), 8.1, INK);
            c.icon(Glyph::Vault, at(loc.entrance), 6.7, TEAL);
        } else {
            c.radar(radar, 82., p / (2. * LIMIT) + 0.5, range / (2. * LIMIT));
            for id in 0..LOCATIONS {
                let loc = job(id).location;
                let q = at(loc.entrance);
                if q.distance(radar) < 75. {
                    let col = if r.job_done(w, id) { TEAL } else { ICE };
                    c.disk(q, 9., INK);
                    c.icon(quests::place_icon(loc), q, 7., col);
                }
            }
        }
        c.ring(radar, 83., 1.3, FAINT);
        c.ring(radar, 87., 1.2, alpha(GOLD, 0.86));
        c.center(130., 665., "N", 16., IVORY);
        let dir = heading(r.yaw);
        let sight = if g.dungeon.is_some() { (81. - player.distance(radar)).clamp(7., 29.) } else { 81. };
        c.tri(
            player,
            player + heading(r.yaw - 0.63) * sight,
            player + heading(r.yaw + 0.63) * sight,
            alpha(IVORY, 0.14),
        );
        c.line(player, player + dir * sight, 1., alpha(IVORY, 0.29));
        if g.motion.mounted {
            super::atlas::draw_trail(c, &self.trail, radar, p, 82. / range, true);
        }
        for (i, site) in SITES.iter().enumerate() {
            let q = at(site.pos);
            if q.distance(radar) < 78. {
                c.icon(site_icon(site.kind), q, 11., site_color(g, i));
            }
        }
        for &id in &g.markers {
            if g.run.used.contains(&id) {
                continue;
            }
            let pt = w.points[id];
            let q = at(pt.pos.flat());
            if q.distance(radar) > 77. {
                continue;
            }
            let (icon, color) = match pt.kind {
                PointKind::Quest(j) => (quests::objective_icon(job(j).kind), GOLD),
                PointKind::Prisoner(_) => (Glyph::Ranger, GOLD),
                PointKind::Fire => (Glyph::Camp, GOLD),
                PointKind::Ladder => (Glyph::Eye, TEAL),
                PointKind::Relic => (Glyph::Star, TEAL),
                PointKind::Herb => (Glyph::Herb, TEAL),
                PointKind::Alarm(i) if !r.free[i] => (Glyph::Alarm, RED),
                PointKind::Cache if w.letters.contains(&id) => (Glyph::Letter, GOLD),
                PointKind::Cache => (Glyph::Cache, IVORY),
                _ => continue,
            };
            c.icon(icon, q, 6.3, color);
        }
        if g.dungeon.is_none() {
            for (id, pos, _) in r.motor_pool_markers(w) {
                if g.motion.mounted && r.snowmobiles[id] != Snowmobile::Riding {
                    continue;
                }
                let q = at(pos.flat());
                if q.distance(radar) < 75. {
                    c.disk(q, 9., INK);
                    c.icon(Glyph::Snowmobile, q, 7., ICE);
                }
            }
        }
        for s in &r.tithes {
            let q = at(s.pos.flat());
            if !s.recovered && q.distance(radar) < 76. {
                c.disk(q, 8.5, INK);
                c.icon(Glyph::Flame, q, 7.6, GOLD);
            }
        }
        for &i in &g.active {
            let a = &g.actors[i];
            if !g.alive(i) {
                continue;
            }
            let q = at(a.pos.flat());
            if q.distance(radar) > 78. {
                continue;
            }
            if a.kind.passive() && a.quarry().is_none() {
                if r.has(Skill::Tracker) || a.tagged > 0. {
                    c.diamond(q, 3.7, TEAL);
                }
            } else if a.tagged > 0. || a.aware() || a.pos.flat().distance(p) < 38. {
                c.disk(q, 4.8, INK);
                c.diamond(q, 4.5, RED);
            }
        }
        if let Some(a) = &g.scout
            && a.visible()
        {
            let q = at(a.pos.flat());
            if q.distance(radar) < 79. {
                c.disk(q, 4.7, INK);
                c.diamond(q, 4., TEAL);
            }
            let color = if a.down() { RED } else { TEAL };
            c.rect(235., 657., 248., 43., alpha(INK, 0.65));
            c.icon(if a.down() { Glyph::Cross } else { Glyph::Ranger }, v(252., 674.), 10., color);
            c.bold(272., 674., a.name, 19., color);
            let status = if a.down() {
                "DOWN"
            } else if g.motion.crouch >= 0.25 {
                "HOLD FIRE"
            } else if a.aiming {
                "COVERING"
            } else {
                "{scout}    /    DISMISS"
            };
            c.right(476., 674., &b.explain(status), 15., IVORY);
            bar(c, v(241., 691.), v(236., 4.), a.hp / r.scout_health(w), color);
        }
        for d in &r.drops {
            let q = at(d.pos.flat());
            if d.better(r) && q.distance(radar) < 77. && w.dungeon_at(d.pos) == g.dungeon {
                c.diamond(q, 5., INK);
                c.diamond(q, 3.4, GOLD);
            }
        }
        for stall in &w.shops {
            let q = at(stall.counter().flat());
            if r.free[stall.site] && q.distance(radar) < 77. {
                let offset = q - radar;
                let q = radar + offset.try_normalize().unwrap_or(-Vec2::Y) * offset.length().max(16.);
                c.disk(q, 8.7, INK);
                c.icon(Glyph::Shop, q, 7., GOLD);
            }
        }
        if let Some(team) = &r.squad {
            let q = radar + (at(team.vehicle()) - radar).clamp_length_max(78.);
            c.disk(q, 8., INK);
            c.icon(Glyph::Frostguard, q, 7., TEAL);
        }
        let q = radar + (at(target) - radar).clamp_length_max(82.);
        c.diamond(q, 7., INK);
        c.icon(Glyph::Pin, q, 6.8, pin_color);
        cursor(c, player, r.yaw, 8., IVORY);
        let col = if r.hp < 36. { RED } else { IVORY };
        c.icon(Glyph::Cross, v(251., 764.), 12., col);
        c.bold(272., 764., &format!("{:.0}", r.hp.ceil()), 29., col);
        c.text(327., 765., &format!("/ {:.0}", r.max_hp().ceil()), 20., SILVER);
        if r.suit().reduction > 0. {
            c.icon(Glyph::Shield, v(417., 765.), 10., TEAL);
            c.bold(437., 765., &format!("{:.1}%", r.suit().reduction), 19., TEAL);
        }
        bar(c, v(241., 791.), v(242., 10.), r.hp / r.max_hp(), 0xc03131ff);
        bar(c, v(241., 811.), v(242., 4.), g.motion.stamina / 100., if r.tea > 0. { GOLD } else { TEAL });
        let kit = if self.touch { 0. } else { c.key(241., 841., b.name(Bind::Heal), SILVER) };
        c.icon(Glyph::Cross, v(259. + kit, 841.), 9., IVORY);
        c.bold(276. + kit, 841., &r.kits.to_string(), 20., IVORY);
        let nade = if self.touch { 0. } else { c.key(362., 841., b.name(Bind::Grenade), SILVER) };
        c.icon(Glyph::Grenade, v(380. + nade, 841.), 10., IVORY);
        c.bold(398. + nade, 841., &r.grenades.to_string(), 20., IVORY);
        let mut x = 244.;
        for (name, t) in [("Tea", r.tea), ("Broth", r.broth), ("Stew", r.stew)] {
            if t > 0. {
                let text = format!("{} {}s", name, t.ceil() as u32);
                c.bold(x, 723., &text, 17., GOLD);
                x += c.width(&text, Face::Bold, 17., 0.) + 16.;
            }
        }
        if let Some(gun) = r.power.gun {
            let q = at(gun.pos.flat());
            if q.distance(radar) < 78. {
                c.disk(q, 8., INK);
                c.icon(Glyph::Bolt, q, 7., TEAL);
            }
        }
        if self.touch
            && let Some(bike) = r.machine()
        {
            let spec = bike.tier.specs();
            let health = bike.hp / spec.hull as f32;
            let col = if health < 0.28 { RED } else { ICE };
            c.rect(548., 741., 504., 127., alpha(INK, 0.78));
            c.bold(568., 767., spec.name, 23., IVORY);
            c.right(1030., 767., &format!("{:.0} km/h", g.speed() * 3.6), 24., IVORY);
            c.bold(568., 805., &format!("Hull   {}", bike.hp.ceil() as u32), 20., col);
            bar(c, v(757., 801.), v(272., 8.), health, col);
            if bike.tier.gun().is_some() {
                let heat = if bike.overheated { RED } else { GOLD };
                c.bold(568., 839., if bike.overheated { "Cooling" } else { "Gun heat" }, 20., heat);
                bar(c, v(757., 835.), v(272., 8.), bike.heat, heat);
            } else {
                c.center(800., 839., "Stick up to boost    /    Park to dismount", 20., GOLD);
            }
        } else if g.motion.mounted || g.motion.gliding {
            if g.motion.gliding {
                let altitude = (r.pos.y - w.height(p)).max(0.);
                c.right(1537., 708., &format!("{altitude:.0} m above ground"), 21., IVORY);
            } else if let Some(id) = r.driving() {
                let town = SITES[w.motor_pools[id].site].name;
                let bike = r.fleet[id];
                let top = if bike.tier.gun().is_some() { 571. } else { 625. };
                c.fade(v(1078., top), v(169., 841. - top), alpha(INK, 0.), alpha(INK, 0.78), true);
                c.rect(1247., top, 310., 841. - top, alpha(INK, 0.78));
                let spec = bike.tier.specs();
                let health = bike.hp / spec.hull as f32;
                let col = if health < 0.28 { RED } else { ICE };
                c.right(1537., 708., &format!("{town}    /    {}", spec.name), 21., ICE);
                c.right(
                    1537.,
                    653.,
                    &format!("Hull    /    {} of {}", bike.hp.ceil() as u32, spec.hull),
                    20.,
                    col,
                );
                c.rect(1287., 672., 250., 7., alpha(INK, 0.88));
                c.rect(1287., 672., 250. * health, 7., col);
                if bike.tier.gun().is_some() {
                    let key = if self.touch { "Fire" } else { "Left click" };
                    let col = if bike.overheated {
                        RED
                    } else if bike.heat > 0.72 {
                        GOLD
                    } else {
                        TEAL
                    };
                    let heat = (bike.heat * 100.).round() as u32;
                    let word = if bike.overheated { "Cooling" } else { "Heat" };
                    c.right(
                        1537.,
                        596.,
                        &format!("{key}   /   {}   /   {word} {heat}%", spec.weapons),
                        20.,
                        col,
                    );
                    c.rect(1287., 615., 250., 7., alpha(INK, 0.88));
                    c.rect(1287., 615., 250. * bike.heat, 7., col);
                }
            }
            c.right(1537., 760., &format!("{}  km/h", (g.speed() * 3.6) as u32), 45., IVORY);
            c.right(
                1537.,
                817.,
                &b.explain(if g.motion.mounted {
                    "{sprint}   Boost      /      {crouch}   Brake      /      {use}   Dismount"
                } else {
                    "{sprint}   Dive      /      {jump}   Close glider"
                }),
                21.,
                GOLD,
            );
        } else if g.hands.throw > 0. {
            if g.hands.throw == PIN {
                let message = match g.hands.object {
                    Throwable::Stone => "Release to throw stone    /    Distract a sentry".into(),
                    Throwable::Bait => {
                        format!("Release {} to throw bait    /    {} meat", b.name(Bind::Bait), r.meat)
                    }
                    Throwable::Grenade => b.explain("Release {grenade} to throw").into_owned(),
                };
                c.center(801., 544., &message, 19., INK);
                c.center(800., 542., &message, 19., GOLD);
            }
        } else if g.hands.laser.is_some() {
            let terms = format!(
                "{GUARDS} elves     /     {COVER_TIME:.0} s cover     /     {:.0} min cooldown",
                BEACON_COOLDOWN / 60.
            );
            c.fade(v(498., 810.), v(302., 50.), alpha(INK, 0.), alpha(INK, 0.84), true);
            c.fade(v(800., 810.), v(302., 50.), alpha(INK, 0.84), alpha(INK, 0.), true);
            c.center(800., 835., &terms, 21., IVORY);
        } else if g.hands.heal <= 0. {
            let gun = r.gun();
            let id = r.weapon();
            let low = r.mag[id] == 0 || (r.mag[id] <= gun.mag / 4 && gun.mag > 4);
            let count = format!("{:02}", r.mag[id]);
            let reserve = if id == PISTOL { "INF".to_owned() } else { format!("{}", r.spare[id]) };
            super::menus::silhouette(c, v(1331., 798.), 0.61, gun.style, alpha(SILVER, 0.92));
            c.right(1476., 788., &count, 54., if low { RED } else { IVORY });
            c.rect(1492., 775., 1.4, 39., FAINT);
            c.bold(1507., 797., &reserve, 24., SILVER);
            c.edge(1260., 827., 293., FAINT);
            let level = r.gun_levels[id];
            let stale = r.stock_level().saturating_sub(level) >= DANGEROUS_GAP as u8;
            c.center(1331., 756., &format!("LV {level}"), 19., if stale { RED } else { GOLD });
            c.bold(1261., 850., gun.name, 21., IVORY);
            for i in 0..4 {
                let p = v(1432. + i as f32 * 34., 849.);
                if r.slots[i].is_none() {
                    c.outline(p.x, p.y - 12., 25., 24., alpha(GREY, 0.42));
                    continue;
                }
                let col = if r.selected == i { GOLD } else { SILVER };
                c.outline(p.x, p.y - 12., 25., 24., col);
                c.center(p.x + 12.5, p.y, &format!("{}", i + 1), 16., col);
            }
            if g.hands.reload > 0. {
                c.center(800., 525., "Reloading", 18., IVORY);
                bar(c, v(740., 546.), v(120., 3.8), 1. - g.hands.reload / r.load_time(), GOLD);
            } else if low {
                c.center(800., 522., &b.explain("{reload}    Reload"), 17., GOLD);
            }
        }
        if g.motion.air && !g.motion.gliding && g.hands.laser.is_none() && r.pos.y - w.height(p) > 2.7 {
            c.center(800., 574., &b.explain("{jump}    Open glider"), 21., IVORY);
        }
    }
}
fn bar(c: &mut Canvas, p: Vec2, size: Vec2, progress: f32, col: Color) {
    c.rect(p.x - 1., p.y - 1., size.x + 2., size.y + 2., alpha(INK, 0.87));
    c.rect(p.x, p.y, size.x, size.y, 0x464548d9);
    c.rect(p.x, p.y, size.x * progress.clamp(0., 1.), size.y, col);
}
fn reticle(c: &mut Canvas, g: &Game, scope: bool, pad: Vec2) {
    let r = if scope { 381. } else { 422. };
    for j in 0..128 {
        let a = heading(j as f32 * TAU / 128.);
        let b = heading((j + 1) as f32 * TAU / 128.);
        let far = c.screen.length();
        c.tri(CENTER + a * r, CENTER + a * far, CENTER + b * far, INK);
        c.tri(CENTER + a * r, CENTER + b * far, CENTER + b * r, INK);
    }
    c.ring(CENTER, r, 7., DARK);
    c.ring(CENTER, r + 7., 1., FAINT);
    for j in 0..4 {
        let d = heading(j as f32 * PI * 0.5);
        c.line(CENTER + d * 7., CENTER + d * r, 1.9, INK);
        c.line(CENTER + d * 148., CENTER + d * r, 5.1, INK);
        for k in 1..6 {
            let p = CENTER + d * k as f32 * 22.;
            c.line(p + d.perp() * 5., p - d.perp() * 5., 1.8, INK);
        }
    }
    c.disk(CENTER, 2.5, RED);
    c.translated(-pad, |c| {
        c.label(60., 66., if scope { "SCOPE" } else { "BINOCULARS" }, 19., GOLD);
        if scope {
            let id = g.run.weapon();
            c.text(60., 106., &format!("{}   /   LV {}", g.run.gun().name, g.run.gun_levels[id]), 20., SILVER);
            let spare = if id == PISTOL { "INF".to_owned() } else { g.run.spare[id].to_string() };
            c.bold(60., 141., &format!("{}   /   {spare} rounds", g.run.mag[id]), 19., IVORY);
        } else {
            c.text(60., 106., "Look at a target to mark it.", 20., SILVER);
        }
    });
    c.translated(pad, |c| c.right(1526., 814., &format!("{:.1} x", g.zoom()), 25., GOLD));
}

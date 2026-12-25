use crate::{
    audio::{Ambience, Audio},
    controls::Bind::*,
    game::{Class, Controls, Game, Run},
    render::{self, Renderer},
    save::{self, Settings},
    ui::{Canvas, Commands, Page, Ui},
    world::World,
};
use glam::{Vec2, vec2};
use std::{collections::HashSet, path::PathBuf};
use winit::{event::MouseButton, keyboard::KeyCode as Key};

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
#[cfg(not(target_arch = "wasm32"))]
pub use desktop::run;
#[cfg(target_arch = "wasm32")]
mod browser;

#[derive(Default)]
struct Input {
    aiming: bool,
    sprinting: bool,
    crouching: bool,
    held: HashSet<Key>,
    mouse: Vec2,
    motion: Vec2,
    stick: Vec2,
    primary: bool,
    secondary: bool,
    middle: bool,
    commands: Commands,
}
impl Input {
    fn reset_edges(&mut self) {
        self.commands = Commands::default();
        self.motion = Vec2::ZERO;
    }
    fn release(&mut self) {
        *self = Self { mouse: self.mouse, ..Self::default() };
    }
    // Toggle modes have different meanings on foot and on a machine.
    // Keep physical movement keys held, but never turn a crouch into a brake.
    fn clear_toggles(&mut self) {
        self.crouching = false;
        self.sprinting = false;
        self.aiming = false;
    }
    fn key(&mut self, k: Key, pressed: bool, repeat: bool) {
        if pressed {
            if self.held.insert(k) && !repeat {
                self.commands.keys.insert(k);
            }
        } else {
            self.held.remove(&k);
        }
    }
    fn button(&mut self, button: MouseButton, pressed: bool) {
        match button {
            MouseButton::Left => {
                self.primary = pressed;
                self.commands.pointer.click |= pressed;
            }
            MouseButton::Middle => {
                self.middle = pressed;
                self.commands.pointer.middle |= pressed;
            }
            MouseButton::Right => {
                self.secondary = pressed;
                self.commands.pointer.right |= pressed;
            }
            _ => (),
        }
    }
    fn cursor(&mut self, pos: Vec2) {
        self.mouse = pos;
        self.commands.pointer.moved = true;
    }
    fn controls(&mut self, s: &Settings) -> Controls {
        let b = &s.bindings;
        let held = |a| b.active(a, |k| self.held.contains(&k));
        let pressed = |a| b.active(a, |k| self.commands.key(k));
        let axis = |plus, minus| (held(plus) as i32 - held(minus) as i32) as f32;
        let slot =
            [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4].into_iter().position(|k| self.commands.key(k));
        let look = self.motion * 0.00206 * s.sensitivity * vec2(1., if s.invert { -1. } else { 1. });
        self.aiming = if b.toggle_aim { self.aiming ^ self.commands.pointer.right } else { self.secondary };
        self.sprinting = if b.toggle_sprint { self.sprinting ^ pressed(Sprint) } else { held(Sprint) };
        self.crouching = if b.toggle_crouch { self.crouching ^ pressed(Crouch) } else { held(Crouch) };
        if self.crouching && pressed(Crouch) && b.toggle_sprint {
            self.sprinting = false;
        }
        if self.sprinting && pressed(Sprint) && b.toggle_crouch {
            self.crouching = false;
        }
        if (held(Scope) || pressed(Beacon)) && b.toggle_aim {
            self.aiming = false;
        }
        Controls {
            movement: vec2(axis(Right, Left), axis(Forward, Back)) + self.stick,
            look,
            fire: self.primary,
            shot: self.commands.pointer.click,
            aim: self.aiming,
            sprint: self.sprinting || self.stick.y > 0.84,
            crouch: self.crouching,
            jump: pressed(Jump),
            heal: pressed(Heal),
            reload: pressed(Reload),
            melee: pressed(Knife),
            stone: pressed(Distract) || self.commands.pointer.middle,
            hold_stone: held(Distract) || self.middle,
            bait: pressed(Bait),
            hold_bait: held(Bait),
            grenade: pressed(Grenade),
            hold_grenade: held(Grenade),
            command_scout: pressed(Scout),
            beacon: pressed(Beacon),
            ability: pressed(Ability),
            interact: pressed(Use),
            scope: held(Scope),
            select: slot,
            scroll: self.commands.pointer.scroll.signum(),
        }
    }
}
struct State {
    gpu: Renderer,
    canvas: Canvas,
    ui: Ui,
    world: World,
    game: Game,
    audio: Option<Audio>,
    settings: Settings,
    input: Input,
    counter_time: f32,
    frames: u32,
    save_timer: f32,
    dir: PathBuf,
    focused: bool,
    hide_hud: bool,
}
impl State {
    fn new(world: World, gpu: Renderer, settings: Settings, dir: PathBuf, audio: Option<Audio>) -> Self {
        let mut canvas = Canvas::new(&gpu, &world);
        canvas.begin(gpu.w, gpu.h);
        let campaigns = save::Campaigns::read(&dir, &world);
        let game = Game::new(
            &world,
            campaigns.current().cloned().unwrap_or_else(|| Run::stationed(&world, Class::Soldier)),
        );
        let ui = Ui::new(campaigns);
        Self {
            gpu,
            canvas,
            ui,
            world,
            game,
            audio,
            settings,
            dir,
            input: Input::default(),
            counter_time: 0.,
            frames: 0,
            save_timer: 0.,
            focused: true,
            hide_hud: false,
        }
    }
    fn save(&mut self) {
        match self.ui.campaigns.save(&self.dir, &self.game.run, &self.world) {
            Ok(()) => {
                self.ui.error = None;
                self.ui.saved_timer = 1.45;
            }
            Err(e) => {
                eprintln!("Failed to save. {e}");
                self.ui.error = Some(format!("Could not save campaign    /    {e}"));
            }
        }
        self.ui.save_requested = false;
        self.game.save_due = false;
        self.save_timer = 0.;
    }
    fn options(&mut self) {
        if let Err(e) = save::write_settings(&self.dir, &self.settings) {
            eprintln!("Settings: {e}");
            self.ui.error = Some(format!("Could not write settings    /    {e}"));
        }
        self.ui.settings_due = false;
        self.gpu.set_scale(self.settings.render_scale);
    }
    fn checkpoint(&mut self) {
        if self.ui.in_game || self.ui.save_requested {
            self.save();
        }
        if self.ui.settings_due {
            self.options();
        }
    }
    fn focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused && self.ui.page == Page::Play {
            self.ui.open(Page::Pause, &mut self.game);
            self.save();
        }
        self.input.release();
        self.audio();
    }
    fn audio(&mut self) {
        let g = &mut self.game;
        if let Some(a) = &mut self.audio {
            let playing = self.ui.page == Page::Play;
            let mut ambience = Ambience::in_world(g, &self.world, &self.settings, playing);
            if !self.focused {
                ambience.volume = 0.;
            }
            a.mix(ambience, g.cues.drain(..));
        } else {
            g.cues.clear();
        }
    }
    fn frame(&mut self, elapsed: f32) -> Result<(), String> {
        let dt = elapsed.clamp(0.0001, 0.12);
        self.frames += 1;
        self.counter_time += elapsed;
        if self.counter_time > 0.62 {
            self.ui.fps = (self.frames as f32 / self.counter_time).round() as u32;
            self.frames = 0;
            self.counter_time = 0.;
        }
        self.canvas.begin(self.gpu.w, self.gpu.h);
        let before = self.ui.page;
        let riding = self.game.motion.mounted;
        self.input.commands.pointer.pos = self.canvas.to_ui(self.input.mouse);
        self.input.commands.pointer.held = self.input.primary;
        self.ui.input(&self.world, &mut self.game, &mut self.settings, &self.input.commands, dt);
        if self.ui.quit {
            return Ok(());
        }
        if self.ui.page == Page::Play && before == Page::Play && self.focused {
            if self.input.commands.key(Key::KeyH) {
                self.hide_hud = !self.hide_hud;
            }
            let mut controls = self.input.controls(&self.settings);
            self.game.difficulty = self.settings.damage_factor();
            // Keep projectiles and collision stable on slow frames without
            // replaying mouse motion or a key press in every substep.
            let steps = (dt * 100.).ceil().max(1.) as usize;
            for _ in 0..steps {
                self.game.update(&self.world, controls, dt / steps as f32);
                controls = controls.held();
            }
            self.save_timer += dt;
            self.ui.signal(&mut self.game);
        }
        if self.ui.page != before {
            self.input.release();
        } else if self.game.motion.mounted != riding {
            self.input.clear_toggles();
        }
        self.input.reset_edges();
        if self.ui.settings_due {
            self.options();
        }
        if self.ui.save_requested || self.ui.in_game && (self.game.save_due || self.save_timer >= 25.) {
            self.save();
        }
        self.audio();
        let aspect = self.gpu.w as f32 / self.gpu.h as f32;
        let mut cam = render::camera(&self.game, aspect, self.settings.fov, self.settings.shake);
        cam.exposure = self.settings.brightness;
        cam.quality = self.settings.quality();
        let mut scene = self.ui.scene(&self.world, &self.game, cam);
        if self.ui.page != Page::Play || !self.hide_hud {
            self.settings.bindings.touch = self.ui.touch;
            self.ui.draw(&mut self.canvas, &self.world, &self.game, &self.settings, cam);
        }
        self.gpu.render(&mut scene, None, |e, v, d, q| self.canvas.flush(e, v, d, q))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toggles_are_edges_and_focus_release_clears_them() {
        let mut options = Settings::default();
        let controls = &mut options.bindings;
        controls.toggle_aim = true;
        controls.toggle_sprint = true;
        controls.toggle_crouch = true;
        controls.rebind(Sprint, Key::KeyZ);
        controls.rebind(Use, Key::KeyF);
        let mut input = Input::default();
        input.commands.keys.insert(Key::KeyZ);
        input.commands.keys.insert(Key::KeyF);
        input.commands.pointer.right = true;
        let press = input.controls(&options);
        assert!(press.sprint && press.aim && press.interact && !press.melee);
        input.reset_edges();
        let hold = input.controls(&options);
        assert!(hold.sprint && hold.aim && !hold.interact);
        input.commands.keys.insert(Key::KeyC);
        input.commands.keys.insert(Key::KeyE);
        let slide = input.controls(&options);
        assert!(!slide.sprint && slide.crouch && slide.aim && slide.melee);
        input.reset_edges();
        let next = input.controls(&options);
        assert!(next.crouch && next.aim);
        input.release();
        let released = input.controls(&options);
        assert!(!released.aim && !released.crouch && !released.sprint);
    }

    #[test]
    fn switching_vehicle_modes_clears_toggles_but_keeps_movement() {
        let mut options = Settings::default();
        options.bindings.toggle_aim = true;
        options.bindings.toggle_sprint = true;
        options.bindings.toggle_crouch = true;
        let mut input = Input { aiming: true, crouching: true, sprinting: true, ..Default::default() };
        input.key(Key::KeyW, true, false);
        input.clear_toggles();
        let next = input.controls(&options);
        assert!(!next.crouch && !next.sprint && !next.aim);
        assert_eq!(next.movement, Vec2::Y);
    }

    #[test]
    fn laser_activation_is_a_rebindable_edge_and_releases_toggle_aim() {
        let mut options = Settings::default();
        options.bindings.toggle_aim = true;
        options.bindings.rebind(Beacon, Key::KeyP);
        let mut input = Input::default();
        input.button(MouseButton::Right, true);
        assert!(input.controls(&options).aim);
        input.reset_edges();
        input.key(Key::KeyL, true, false);
        assert!(!input.controls(&options).beacon);
        input.key(Key::KeyP, true, false);
        let pressed = input.controls(&options);
        assert!(pressed.beacon && !pressed.aim && !pressed.held().beacon);
        input.reset_edges();
        input.key(Key::KeyP, true, true);
        assert!(!input.controls(&options).beacon);
    }

    #[test]
    fn toggled_sprint_into_crouch_starts_a_slide() {
        let mut options = Settings::default();
        options.bindings.toggle_sprint = true;
        options.bindings.toggle_crouch = true;
        options.bindings.rebind(Sprint, Key::KeyZ);
        let mut input = Input::default();
        let w = crate::world::test_world();
        let mut game = Game::new(w, Run::fresh(w));
        input.held.insert(Key::KeyW);
        input.commands.keys.insert(Key::KeyZ);
        for _ in 0..35 {
            game.update(w, input.controls(&options), 0.01);
            input.reset_edges();
        }
        assert!(game.motion.sprint);
        input.commands.keys.insert(Key::KeyC);
        game.update(w, input.controls(&options), 0.01);
        assert!(game.motion.slide > 0.65);
        assert!(!input.sprinting && !game.motion.sprint);
    }
}

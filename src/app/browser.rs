//! Thin WASM boundary. JavaScript owns the DOM, user activation and the
//! presentation clock. State, input edges and campaign rules live in Rust.
use super::*;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use winit::keyboard::PhysicalKey;

#[wasm_bindgen]
pub struct BrowserGame {
    state: State,
    pending: Arc<AtomicU32>,
    fault: Arc<Mutex<Option<String>>>,
}

#[wasm_bindgen]
pub async fn launch(canvas: HtmlCanvasElement, force_gl: bool, touch: bool) -> Result<BrowserGame, JsValue> {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    let dir = save::location();
    let mut settings = save::read_settings(&dir);
    // Browsers only allow fullscreen following a fresh user gesture.
    settings.fullscreen = false;
    let world = World::new();
    let gpu = Renderer::new(
        (canvas.clone(), force_gl),
        &world,
        canvas.width(),
        canvas.height(),
        settings.render_scale,
    )
    .await?;
    let fault = Arc::new(Mutex::new(None));
    if !gpu.webgl {
        let lost = fault.clone();
        gpu.device.set_device_lost_callback(move |_, message| {
            *lost.lock().unwrap() = Some(format!("Lost WebGPU device. {message}"));
        });
        let error = fault.clone();
        gpu.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            *error.lock().unwrap() = Some(e.to_string());
        }));
    }
    let mut state = State::new(world, gpu, settings, dir, None);
    state.ui.touch = touch;
    Ok(BrowserGame { state, pending: Arc::default(), fault })
}

#[wasm_bindgen]
impl BrowserGame {
    #[wasm_bindgen(getter)]
    pub fn webgl(&self) -> bool {
        self.state.gpu.webgl
    }

    #[wasm_bindgen(getter)]
    pub fn temporary(&self) -> bool {
        save::temporary()
    }

    #[wasm_bindgen(getter)]
    pub fn playing(&self) -> bool {
        self.state.ui.page == Page::Play
    }

    #[wasm_bindgen(getter)]
    pub fn passenger(&self) -> bool {
        self.state.game.run.opening == crate::game::Opening::Truck
    }

    // Undefined on foot. Both unarmed and armed machines have driving controls.
    #[wasm_bindgen(getter)]
    pub fn mounted_guns(&self) -> Option<bool> {
        self.state.game.run.machine().map(|bike| bike.tier.gun().is_some())
    }

    #[wasm_bindgen(getter)]
    pub fn at_motor_pool(&self) -> bool {
        self.state.game.exchange_bay(&self.state.world).is_some()
    }

    #[wasm_bindgen(getter)]
    pub fn power_row(&self) -> f32 {
        if self.state.hide_hud || !self.playing() {
            return 0.;
        }
        self.state.ui.power_row(&self.state.game).unwrap_or(0.)
    }

    #[wasm_bindgen(getter)]
    pub fn screen(&self) -> String {
        format!("{:?}", self.state.ui.page)
    }

    #[wasm_bindgen(getter)]
    pub fn fullscreen(&self) -> bool {
        self.state.settings.fullscreen
    }

    #[wasm_bindgen(setter)]
    pub fn set_fullscreen(&mut self, active: bool) {
        self.state.settings.fullscreen = active;
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.state.gpu.resize(width, height);
    }

    // Allow the first frame to finish behind the loading artwork, then
    // keep at most two frames in flight on a slow WebGPU adapter.
    pub fn ready(&self, loading: bool) -> Result<bool, JsValue> {
        if let Some(message) = self.fault.lock().unwrap().as_ref() {
            return Err(JsValue::from_str(message));
        }
        Ok(self.pending.load(Ordering::Relaxed) <= u32::from(!loading))
    }

    pub fn frame(&mut self, seconds: f32) -> Result<bool, JsValue> {
        self.state.frame(seconds)?;
        if self.state.ui.quit {
            self.state.checkpoint();
            return Ok(false);
        }
        if !self.webgl() {
            let pending = self.pending.clone();
            pending.fetch_add(1, Ordering::Relaxed);
            self.state.gpu.queue.on_submitted_work_done(move || {
                pending.fetch_sub(1, Ordering::Relaxed);
            });
        }
        Ok(true)
    }

    pub fn focus(&mut self, focused: bool) {
        self.state.focus(focused);
    }

    pub fn checkpoint(&mut self) {
        self.state.checkpoint();
    }

    pub fn key(&mut self, code: &str, down: bool, repeat: bool) {
        if let PhysicalKey::Code(key) = PhysicalKey::from_key_code_attribute_value(code) {
            self.state.input.key(key, down, repeat);
        }
    }

    pub fn stick(&mut self, x: f32, y: f32) {
        self.state.input.stick = vec2(x, y).clamp_length_max(1.);
    }

    // Touch buttons follow rebindings. The two latched buttons already
    // carry their desired state, regardless of the keyboard toggle modes.
    pub fn touch_action(&mut self, action: &str, active: bool) {
        let input = &mut self.state.input;
        let bindings = &self.state.settings.bindings;
        let bind = match action {
            "aim" => {
                input.aiming = active;
                input.secondary = active;
                return;
            }
            "crouch" if bindings.toggle_crouch => {
                input.crouching = active;
                return;
            }
            "crouch" => Crouch,
            "use" => Use,
            "jump" => Jump,
            "reload" => Reload,
            "scan" => Scope,
            "knife" => Knife,
            "heal" => Heal,
            "scout" => Scout,
            "beacon" => Beacon,
            "power" | "ability" => Ability,
            "grenade" => Grenade,
            "bait" => Bait,
            "stone" => Distract,
            _ => return,
        };
        input.key(bindings.key_for(bind), active, false);
    }

    pub fn button(&mut self, button: i16, down: bool) {
        let button = match button {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            _ => return,
        };
        self.state.input.button(button, down);
    }

    pub fn cursor(&mut self, x: f32, y: f32) {
        self.state.input.cursor(vec2(x, y));
    }

    pub fn look(&mut self, dx: f32, dy: f32) {
        if self.playing() {
            self.state.input.motion += vec2(dx, dy);
        }
    }

    pub fn wheel(&mut self, delta: i32) {
        self.state.input.commands.pointer.scroll = delta.signum();
    }

    pub fn enable_audio(&mut self, rate: u32) {
        self.state.audio = Some(Audio::new(rate.clamp(8000, 192000)));
        self.state.audio();
    }

    pub fn sound(&mut self, left: &mut [f32], right: &mut [f32]) {
        if let Some(synth) = self.state.audio.as_mut() {
            for (l, r) in left.iter_mut().zip(right) {
                (*l, *r) = synth.next();
            }
        }
    }
}

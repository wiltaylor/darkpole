//! Effects and score. The same stereo mixer feeds CPAL on the
//! desktop and scheduled Web Audio buffers in the browser.
mod score;
mod signals;
use crate::{
    game::{Cue, Sound, Style},
    math::Rng,
    world::Biome,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
pub struct Ambience {
    theme: score::Theme,
    boss: f32,
    pub volume: f32,
    pub music: f32,
    pub wind: f32,
    vault: f32,
    pub rev: f32,
    guard_rev: f32,
    guard_pan: f32,
    guard_gain: f32,
    pub danger: f32,
    pub fire: f32,
}
impl Ambience {
    pub fn in_world(
        g: &crate::game::Game,
        w: &crate::world::World,
        settings: &crate::save::Settings,
        playing: bool,
    ) -> Self {
        use crate::{
            math::{Planar, heading},
            world::PointKind,
        };
        let fire = if playing {
            w.near_points(g.run.pos.flat(), 9.)
                .filter(|(_, p)| p.kind == PointKind::Fire)
                .map(|(_, p)| 1. - p.pos.distance(g.run.pos) / 9.)
                .fold(0f32, f32::max)
        } else {
            0.
        };
        let (guard_rev, guard_pan, guard_gain) =
            g.run.squad.as_ref().filter(|_| playing).map_or((0., 0., 0.), |s| {
                let offset = s.vehicle() - g.run.pos.flat();
                let pan = heading(g.run.yaw).perp().dot(offset.normalize_or_zero());
                let gain = 1. / (1. + offset.length() * 0.046);
                let rev = if s.phase() == crate::game::Phase::Covering { 0. } else { 0.26 + s.speed() * 0.031 };
                (rev, pan, gain)
            });
        Self {
            vault: g.dungeon.map_or(0., |id| {
                let depth = crate::world::job(id).location.local(g.run.pos.flat()).y;
                crate::math::smooth(3., 25., depth)
            }),
            guard_rev,
            guard_pan,
            guard_gain,
            theme: score::Theme::for_game(g, playing),
            boss: if playing && (g.nearest_boss.is_some() || g.run.heart.is_some()) { 1. } else { 0. },
            volume: settings.volume,
            music: settings.music,
            wind: if g.motion.gliding && playing {
                (g.storm * 0.65 + g.motion.velocity.length() * 0.024).min(1.5)
            } else {
                g.storm
            },
            rev: if playing && g.run.opening == crate::game::Opening::Truck {
                0.52 * crate::math::smooth(crate::game::IMPACT + 0.5, crate::game::IMPACT, g.run.seconds)
            } else if g.motion.mounted && playing {
                0.22 + g.speed() * 0.016
            } else {
                0.
            },
            danger: if g.danger() && playing { 1. } else { 0. },
            fire,
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use native::Audio;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use cpal::{
        FromSample, SampleFormat, SizedSample,
        traits::{DeviceTrait, HostTrait, StreamTrait},
    };
    use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

    enum Message {
        Cue(Cue),
        Mix(Ambience),
    }
    pub struct Audio {
        _stream: cpal::Stream,
        sender: SyncSender<Message>,
    }
    impl Audio {
        pub fn new() -> Result<Self, String> {
            let device = cpal::default_host().default_output_device().ok_or("No audio output")?;
            let output = device.default_output_config().map_err(|e| e.to_string())?;
            let (sender, rx) = sync_channel(192);
            let config = output.config();
            let stream = match output.sample_format() {
                SampleFormat::F32 => stream::<f32>(&device, config, rx),
                SampleFormat::I16 => stream::<i16>(&device, config, rx),
                SampleFormat::U16 => stream::<u16>(&device, config, rx),
                _ => return Err("Unsupported audio format".into()),
            }?;
            stream.play().map_err(|e| e.to_string())?;
            Ok(Self { _stream: stream, sender })
        }
        pub fn mix(&self, ambience: Ambience, cues: impl Iterator<Item = Cue>) {
            let _ = self.sender.try_send(Message::Mix(ambience));
            for cue in cues {
                let _ = self.sender.try_send(Message::Cue(cue));
            }
        }
    }
    fn stream<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: cpal::StreamConfig,
        rx: Receiver<Message>,
    ) -> Result<cpal::Stream, String> {
        let channels = config.channels as usize;
        let mut synth = Synth::new(config.sample_rate);
        device
            .build_output_stream(
                config,
                move |data: &mut [T], _| {
                    while let Ok(msg) = rx.try_recv() {
                        match msg {
                            Message::Mix(mix) => synth.target = mix,
                            Message::Cue(c) => synth.play(c),
                        }
                    }
                    for frame in data.chunks_exact_mut(channels) {
                        let (l, r) = synth.next();
                        let center = (l + r) * 0.5;
                        if channels == 1 {
                            frame[0] = T::from_sample(center);
                        } else {
                            frame[0] = T::from_sample(l);
                            frame[1] = T::from_sample(r);
                            frame[2..].fill(T::from_sample(0.));
                        }
                    }
                },
                |err| eprintln!("Audio device: {err}"),
                None,
            )
            .map_err(|e| e.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) type Audio = Synth;

#[cfg(target_arch = "wasm32")]
impl Synth {
    pub fn mix(&mut self, ambience: Ambience, cues: impl Iterator<Item = Cue>) {
        self.target = ambience;
        for cue in cues {
            self.play(cue);
        }
    }
}

#[derive(Clone, Copy)]
struct Voice {
    score: bool,
    time: f32,
    length: f32,
    freq: f32,
    end: f32,
    gain: f32,
    pan: f32,
    noise: f32,
    filter: f32,
    state: f32,
    phase: f32,
    attack: f32,
}
pub(crate) struct Synth {
    voices: Vec<Voice>,
    signals: signals::Bank,
    pub(crate) target: Ambience,
    mix: Ambience,
    dt: f32,
    rng: Rng,
    clock: u64,
    next_beat: u64,
    beat: u32,
    rate: u32,
    wind: f32,
    bass: f32,
    engine: f32,
    snowmobile: f32,
    delay: Vec<f32>,
    pointer: usize,
}
impl Synth {
    pub(crate) fn new(rate: u32) -> Self {
        Self {
            voices: Vec::with_capacity(96),
            signals: signals::Bank::new(rate),
            target: Ambience::default(),
            mix: Ambience::default(),
            dt: 1. / rate as f32,
            rng: Rng::new(77),
            clock: 0,
            next_beat: 0,
            beat: 0,
            rate,
            wind: 0.,
            bass: 0.,
            engine: 0.,
            snowmobile: 0.,
            delay: vec![0.; (rate as usize * 37) / 100],
            pointer: 0,
        }
    }
    pub(crate) fn play(&mut self, cue: Cue) {
        use Sound::*;
        use Style::*;
        let pitch = self.rng.range(0.946, 1.054);
        let mut tone =
            |offset: f32, base: f32, end: f32, length: f32, gain: f32, noise: f32, filter: f32, attack: f32| {
                if self.voices.len() < 95 {
                    self.voices.push(Voice {
                        score: false,
                        time: -offset,
                        length,
                        freq: base * pitch,
                        end: end * pitch,
                        gain: gain * cue.gain,
                        pan: cue.pan.clamp(-1., 1.),
                        noise,
                        filter,
                        state: 0.,
                        phase: 0.,
                        attack,
                    });
                }
            };
        match cue.sound {
            Windup(b) => self.signals.play(signals::windup(b), cue.gain, cue.pan),
            Ability(class) => self.signals.play(signals::ability(class), cue.gain, cue.pan),
            Radio(inbound) => {
                let (a, b) = if inbound { (680., 1020.) } else { (1020., 680.) };
                tone(0., 0., 0., 0.27, 0.3, 1., 0.31, 0.006);
                tone(0.04, a, a, 0.13, 0.14, 0.02, 0.51, 0.003);
                tone(0.15, b, b, 0.26, 0.14, 0.03, 0.51, 0.004);
                tone(0.23, 0., 0., 0.14, 0.14, 1., 0.34, 0.005);
            }
            Pulse => {
                for t in [0., 0.125] {
                    tone(t, 74., 34., 0.279, 0.76, 0.17, 0.15, 0.01);
                    tone(t, 194., 82., 0.14, 0.18, 0.37, 0.16, 0.015);
                }
            }
            Bells => {
                for i in 0..6 {
                    let delay = i as f32 * 0.215;
                    let f = if i % 2 == 0 { 559. } else { 440. };
                    tone(delay, f, f - 2., 0.73, 0.146, 0.01, 1., 0.002);
                    tone(delay, f * 2.71, f * 2.688, 0.39, 0.13, 0.04, 0.8, 0.001);
                    tone(delay, f * 0.5, f * 0.499, 1.2, 0.158, 0.01, 0.93, 0.004);
                }
            }
            Shot(Bow | Crossbow) => {
                tone(0., 246., 79., 0.31, 0.31, 0.29, 0.5, 0.001);
                tone(0.032, 1190., 376., 0.23, 0.19, 0.58, 0.71, 0.013);
            }
            Shot(style) => {
                let (base, gain, len) = match style {
                    Scatter | Auto | Fire => (191., 0.96, 0.74),
                    Heavy | Long | Launcher => (155., 0.97, 0.93),
                    Pistol => (818., 0.39, 0.32),
                    Smg => (296., 0.61, 0.23),
                    Revolver => (264., 0.93, 0.65),
                    _ => (233., 0.82, 0.46),
                };
                tone(0., base, 44., len * 0.62, gain * 0.86, 0.24, 0.49, 0.0004);
                tone(0., 0., 0., 0.113, gain, 1., 0.89, 0.0002);
                tone(0.009, 0., 0., len, gain * 1.43, 1., 0.087, 0.003);
                tone(0.069, 2370., 1860., 0.12, 0.103, 0.59, 0.7, 0.001);
                if matches!(style, Frost | Arc) {
                    tone(0.01, 963., 120., 0.54, 0.19, 0.08, 0.33, 0.007);
                }
            }
            Brass => {
                tone(0., 3870., 3030., 0.056, 0.032, 0.42, 0.59, 0.0002);
                tone(0.104, 2981., 2817., 0.038, 0.018, 0.19, 0.58, 0.0001);
            }
            Reload | Click | Page => {
                tone(0., 1740., 486., 0.083, 0.19, 0.54, 0.91, 0.001);
                tone(0.03, 377., 101., 0.104, 0.24, 0.45, 0.61, 0.001);
                if matches!(cue.sound, Reload) {
                    tone(0.29, 381., 119., 0.29, 0.29, 0.63, 0.66, 0.003);
                    tone(0.47, 2370., 308., 0.15, 0.19, 0.71, 0.76, 0.001);
                }
            }
            Step | Land => {
                let gain = if matches!(cue.sound, Step) { 0.16 } else { 0.49 };
                tone(0., 91., 23., 0.231, gain, 0.36, 0.037, 0.006);
                tone(0.004, 0., 0., 0.24, gain, 1., 0.34, 0.011);
                tone(0.056, 0., 0., 0.149, gain * 0.56, 1., 0.74, 0.029);
            }
            IceStep => {
                tone(0., 219., 92., 0.185, 0.22, 0.28, 0.57, 0.002);
                tone(0.017, 0., 0., 0.12, 0.15, 1., 0.9, 0.014);
                tone(0.035, 636., 369., 0.29, 0.045, 0.26, 0.46, 0.002);
            }
            StoneStep => {
                tone(0., 142., 71., 0.134, 0.146, 0.26, 0.23, 0.002);
                tone(0.002, 817., 213., 0.068, 0.099, 0.76, 0.54, 0.001);
                tone(0.047, 271., 124., 0.117, 0.084, 0.54, 0.28, 0.003);
            }
            March => {
                tone(0., 137., 58., 0.248, 0.22, 0.39, 0.16, 0.003);
                tone(0.013, 397., 131., 0.16, 0.17, 0.87, 0.48, 0.015);
                tone(0.046, 1927., 1680., 0.18, 0.029, 0.16, 0.44, 0.003);
            }
            Hoof => {
                tone(0., 159., 57., 0.16, 0.14, 0.44, 0.084, 0.008);
                tone(0.059, 116., 43., 0.13, 0.13, 0.74, 0.32, 0.005);
            }
            Arrow | Knife => {
                tone(0., 658., 87., 0.36, 0.36, 0.83, 0.54, 0.053);
                tone(0.11, 144., 36., 0.23, 0.19, 0.49, 0.43, 0.006);
            }
            Hit | Kill | Head | Impact => {
                tone(0., 496., 51., 0.186, 0.42, 0.63, 0.64, 0.001);
                if !matches!(cue.sound, Impact) {
                    tone(0., 1620., 811., 0.089, 0.14, 0.16, 0.51, 0.001);
                }
                if matches!(cue.sound, Kill | Head) {
                    tone(0.01, 813., 347., 0.258, 0.159, 0.23, 0.63, 0.0008);
                }
            }
            Hurt => {
                tone(0., 176., 37., 0.42, 0.63, 0.41, 0.269, 0.001);
                tone(0.009, 0., 0., 0.61, 0.88, 1., 0.028, 0.011);
            }
            Boom => {
                tone(0., 117., 26., 1.532, 0.95, 0.37, 0.46, 0.002);
                tone(0., 0., 0., 0.31, 0.95, 1., 0.9, 0.004);
                tone(0.079, 0., 0., 1.81, 2.5, 1., 0.047, 0.014);
            }
            Howl | Boss | Death => {
                let f = if matches!(cue.sound, Howl) { 183. } else { 82. };
                for off in [0., 2.3, 5.5] {
                    tone(0., f + off, f * 0.49, 2.45, 0.28, 0.42, 0.17, 0.16);
                }
                tone(0., 0., 0., 1.8, 0.96, 1., 0.047, 0.2);
            }
            Alarm => {
                for j in 0..3 {
                    let t = j as f32 * 0.45;
                    tone(t, 264., 207., 0.83, 0.35, 0.01, 0.34, 0.1);
                    tone(t, 532., 433., 0.76, 0.23, 0.19, 0.28, 0.089);
                }
            }
            Pickup | Heal | Skill | Secret | Travel => {
                let f = if matches!(cue.sound, Pickup | Heal) { 603. } else { 293.66 };
                for j in 0..3 {
                    let hz = f * [1., 1.5, 1.996][j];
                    tone(j as f32 * 0.085, hz, hz, 1.32, 0.104, 0.03, 0.21, 0.009);
                }
            }
            Bell | Victory => {
                for n in 0..if matches!(cue.sound, Victory) { 4 } else { 1 } {
                    let freq = [146.83, 220., 277.18, 293.66][n];
                    for (f, g) in [
                        (0.5, 0.21),
                        (1., 0.21),
                        (1.197, 0.09),
                        (1.504, 0.14),
                        (2.006, 0.074),
                        (2.53, 0.053),
                        (4.01, 0.046),
                    ] {
                        tone(n as f32 * 0.95, freq * f, freq * f, 5.7, g, 0.006, 0.17, 0.009);
                    }
                }
            }
        }
    }
    pub(crate) fn next(&mut self) -> (f32, f32) {
        if self.clock >= self.next_beat {
            self.music();
        }
        self.clock += 1;
        let dt = self.dt;
        let t = (self.clock % (self.rate as u64 * 3600)) as f32 * dt;
        let approach = |x: &mut f32, y: f32| *x += (y - *x) * dt * 13.;
        approach(&mut self.mix.volume, self.target.volume);
        approach(&mut self.mix.music, self.target.music);
        approach(&mut self.mix.wind, self.target.wind);
        approach(&mut self.mix.vault, self.target.vault);
        approach(&mut self.mix.rev, self.target.rev);
        approach(&mut self.mix.guard_rev, self.target.guard_rev);
        approach(&mut self.mix.guard_pan, self.target.guard_pan);
        approach(&mut self.mix.guard_gain, self.target.guard_gain);
        approach(&mut self.mix.fire, self.target.fire);
        approach(&mut self.mix.danger, self.target.danger);
        approach(&mut self.mix.boss, self.target.boss);
        let raw = self.rng.range(-1., 1.);
        self.wind += 0.031 * (raw - self.wind);
        self.bass += 0.0049 * (self.wind - self.bass);
        let mix = self.mix;
        let gust = 0.66 + 0.22 * (t * 0.61).sin() + 0.17 * (t * 1.35).sin();
        let mut base = (self.wind * 0.089 + self.bass * 0.29) * gust * (0.87 + mix.wind * 2.1);
        base *= 1. - mix.vault * 0.95;
        self.engine = (self.engine + (27. + mix.rev * 76.) * dt).fract();
        base += mix.rev
            * (0.117 * (self.engine * TAU).sin() + 0.045 * (self.engine * TAU * 2.).sin() + 0.19 * self.wind);
        base += mix.fire * (self.wind * 0.114 + if raw > 0.998 { 0.113 } else { 0. });
        let mut l = base;
        let mut r = base;
        if mix.guard_rev > 0.001 {
            self.snowmobile = (self.snowmobile + (32. + mix.guard_rev * 66.) * dt).fract();
            let phase = TAU * self.snowmobile;
            let rumble = (1. - mix.vault * 0.92)
                * mix.guard_gain
                * mix.guard_rev
                * (0.26 * phase.sin() + 0.12 * (phase * 3.).sin() + 0.45 * self.wind);
            l += rumble * (1. - mix.guard_pan * 0.81);
            r += rumble * (1. + mix.guard_pan * 0.81);
        }
        self.voices.retain_mut(|v| {
            v.time += dt;
            if v.time < 0. {
                return true;
            }
            let u = v.time / v.length;
            if u >= 1. {
                return false;
            }
            let k = 1. - u;
            let freq = v.end + (v.freq - v.end) * k * k * k * k * k * k;
            v.phase = (v.phase + freq * dt).fract();
            v.state += (self.rng.range(-1., 1.) - v.state) * v.filter;
            let wave = (v.phase * TAU).sin() * (1. - v.noise) + v.noise * v.state;
            let gain = if v.score { v.gain * mix.music } else { v.gain };
            let val = gain * wave * (v.time / v.attack).min(1.) * k * k;
            l += val * (1. - v.pan * 0.69);
            r += val * (1. + v.pan * 0.69);
            true
        });
        self.signals.mix(&mut l, &mut r);
        // Earlier stereo reflections bounce off stone a few metres away.
        // Cross-fade them as the listener walks below the open stairwell.
        let delayed = self.delay[self.pointer];
        if mix.vault > 0.001 {
            let sample = |ms| {
                let age = self.rate as usize * ms / 1000;
                self.delay[(self.pointer + self.delay.len() - age) % self.delay.len()]
            };
            let early = sample(39);
            let late = sample(77);
            l += mix.vault * (0.59 * early + 0.36 * late);
            r += mix.vault * (0.37 * early + 0.53 * sample(63));
        }
        self.delay[self.pointer] = 0.14 * (l + r) + delayed * (0.43 + 0.14 * mix.vault);
        self.pointer = (self.pointer + 1) % self.delay.len();
        let limit = |x: f32| (x * mix.volume * 0.96).tanh() * 0.89;
        (limit(l + delayed), limit(r + delayed * 0.91))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_district_and_class_has_an_audible_directional_signal() {
        use crate::{game::CLASSES, world::BIOMES};
        let mut fingerprints = std::collections::HashSet::new();
        for sound in BIOMES.into_iter().map(Sound::Windup).chain(CLASSES.into_iter().map(Sound::Ability)) {
            let mut s = Synth::new(24000);
            s.target.volume = 1.;
            s.next_beat = 24000;
            s.play(Cue { sound, gain: 1., pan: -1. });
            let mut l = 0.;
            let mut r = 0.;
            let mut signature = Vec::new();
            for i in 0..12000 {
                let (a, b) = s.next();
                l += a * a;
                r += b * b;
                if i % 120 == 0 {
                    signature.push((a * 1024.) as i32);
                }
            }
            assert!(l > r * 2. && r > 0.01, "{sound:?} left {l} right {r}");
            assert!(fingerprints.insert(signature), "Duplicate cue for {sound:?}");
        }
    }
    #[test]
    fn province_theme_follows_the_atlas_across_biome_borders() {
        use crate::{
            game::{Game, Run},
            world::{BIOMES, SITES, test_world},
        };
        use score::Theme::*;
        let w = test_world();
        let mut g = Game::new(w, Run::fresh(w));
        for area in BIOMES {
            g.run.pos = w.ground(SITES[area.seat()].pos);
            g.scan(w);
            let theme = score::Theme::for_game(&g, true);
            let expected = if area == Biome::Crown {
                King
            } else {
                [Thorn, Mere, March, Spine][SITES[area.seat()].region]
            };
            assert_eq!(theme, expected);
            assert_eq!(score::Theme::for_game(&g, false), King);
        }
    }
    #[test]
    fn stone_reflections_build_on_the_stair_and_stop_above_the_roof() {
        use crate::game::{Game, Run};
        use crate::world::{self, DEPTH, LID};
        let w = world::test_world();
        let mut g = Game::new(w, Run::fresh(w));
        let loc = world::job(0).location;
        let mut reflections = |depth, height| {
            g.run.pos = w.ground(loc.at(0., depth)) + glam::Vec3::Y * height;
            g.scan(w);
            Ambience::in_world(&g, w, &Default::default(), true).vault
        };
        assert_eq!(reflections(-1., 0.), 0.);
        assert!((reflections(14., 0.) - 0.5).abs() < 0.001);
        assert_eq!(reflections(37., 0.), 1.);
        assert_eq!(reflections(37., DEPTH + LID), 0.);
    }

    #[test]
    fn mixer_is_stereo_bounded_and_fades_to_silence() {
        let mut synth = Synth::new(48000);
        synth.target =
            Ambience { volume: 1., music: 1., danger: 1., wind: 1., fire: 1., rev: 1., ..Ambience::default() };
        for _ in 0..48000 {
            synth.next();
        }
        let mut power = [0.; 2];
        for sound in [Sound::Shot(Style::Rifle), Sound::Boom, Sound::Bell] {
            synth.play(Cue { sound, gain: 1., pan: 1. });
            for _ in 0..11_000 {
                let (left, right) = synth.next();
                assert!(left.abs() < 0.901 && right.abs() < 0.901);
                power[0] += left * left;
                power[1] += right * right;
            }
        }
        assert!(power[1] > power[0] * 1.45 && power[0] > 0.1);
        for _ in 0..400 {
            synth.play(Cue { sound: Sound::Victory, gain: 1., pan: 0. });
        }
        assert!(synth.voices.len() <= 96);
        synth.target = Ambience::default();
        for _ in 0..96_000 {
            synth.next();
        }
        let (l, r) = synth.next();
        assert!(l.abs() < 0.00001 && r.abs() < 0.00001);
    }

    #[test]
    fn score_travels_with_the_player() {
        use crate::{
            game::{Game, Run},
            save::Settings,
            world::{CITADEL, SITES, test_world},
        };
        use score::Theme::*;
        let world = test_world();
        let mut g = Game::new(world, Run::fresh(world));
        let settings = Settings::default();
        let theme = |g: &Game| Ambience::in_world(g, world, &settings, true).theme;
        assert_eq!(theme(&g), Hearth);
        assert_eq!(Ambience::in_world(&g, world, &settings, false).theme, King);
        for (site, expected) in [(1, Thorn), (5, Mere), (9, March), (13, Spine), (CITADEL, King)] {
            g.run.pos = world.ground(SITES[site].pos);
            g.scan(world);
            assert_eq!(theme(&g), expected);
        }
        g.run.free[CITADEL] = true;
        assert_eq!(theme(&g), Dawn);
    }
    #[test]
    fn music_slider_mutes_existing_notes_but_leaves_ambient_sound() {
        let mut s = Synth::new(22050);
        s.target = Ambience { volume: 1., music: 1., theme: score::Theme::Hearth, ..Ambience::default() };
        let mut power = [0.; 2];
        for (i, level) in power.iter_mut().enumerate() {
            if i == 1 {
                s.target.music = 0.;
            }
            for _ in 0..44100 {
                s.next();
            }
            for _ in 0..22050 {
                let (l, r) = s.next();
                *level += l * l + r * r;
                assert!(s.voices.len() <= 55);
            }
        }
        assert!(power[0] > power[1] * 5. && power[1] > 0.);
        assert!(s.voices.iter().any(|v| v.score && v.time > 3.5));
    }
}

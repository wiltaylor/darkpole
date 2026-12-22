//! The score follows a shared pulse. Each province has its own tune, timbre
//! and harmonic movement. Existing notes decay across a change of scene.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) enum Theme {
    Hearth,
    Thorn,
    Mere,
    March,
    Spine,
    #[default]
    King,
    Dawn,
}
use Theme::*;
impl Theme {
    pub(super) fn for_game(g: &crate::game::Game, playing: bool) -> Self {
        use crate::math::Planar;
        use crate::world::{CITADEL, region};
        if g.run.free[CITADEL] {
            Dawn
        } else if !playing || g.site == Some(CITADEL) {
            King
        } else if g.home() {
            Hearth
        } else {
            [Thorn, Mere, March, Spine][region(g.run.pos.flat())]
        }
    }
    fn bass(self) -> [i32; 8] {
        match self {
            Thorn => [0, 0, -4, -2, 0, 3, -5, -2],
            Mere => [0, 3, 5, -4, 0, -7, -4, -2],
            March => [0, 0, 1, 0, -2, -4, -5, -7],
            Spine => [0, -5, -4, -7, 0, -2, -7, -4],
            Hearth => [0, -4, 3, -2, 0, 3, -4, -5],
            King => [0, 1, 0, -5, 0, -2, -4, -5],
            Dawn => [0, 5, -3, -5, 0, -3, 5, -5],
        }
    }
    /// Intervals from the bass. A dash in the part is represented by REST.
    fn part(self) -> [i32; 16] {
        const R: i32 = REST;
        match self {
            Thorn => [12, R, R, 19, 15, R, 14, R, R, 7, R, R, 12, 10, R, R],
            Mere => [24, R, 31, 27, R, 26, R, R, 19, R, 24, R, 31, 26, R, R],
            March => [12, R, 7, R, 13, 12, R, 7, 0, R, R, 10, 7, R, 3, R],
            Spine => [19, R, R, 20, 19, R, 15, R, 12, R, 14, R, 15, R, R, R],
            Hearth => [24, 19, R, 22, 15, R, 17, 19, 24, R, 27, 26, 24, 19, R, R],
            King => [12, R, R, 13, 19, R, 18, R, 7, R, R, 8, 12, R, 3, R],
            Dawn => [24, R, 28, 31, 26, 28, R, 24, 19, 21, 24, R, 28, 31, 33, R],
        }
    }
}
const REST: i32 = -60;
fn note(semitones: i32) -> f32 {
    73.41619 * 2_f32.powf(semitones as f32 / 12.)
}

impl Synth {
    #[expect(clippy::too_many_arguments, reason = "One row of a score specifies the complete voice envelope")]
    fn layer(&mut self, start: f32, f: f32, end: f32, amp: f32, pan: f32, span: f32, rise: f32, noise: f32) {
        // Leave headroom in the voice pool for a burst of shots and impacts.
        if self.voices.len() < 55 && amp > 0.0003 {
            self.voices.push(Voice {
                score: true,
                time: -start,
                length: span,
                freq: f,
                end,
                gain: amp,
                pan,
                noise,
                filter: 0.084,
                state: 0.,
                phase: 0.,
                attack: rise,
            });
        }
    }
    pub(super) fn music(&mut self) {
        let theme = self.target.theme;
        let threat = self.mix.danger;
        let boss = self.mix.boss;
        let beat = self.beat;
        let k = beat as usize % 16;
        let bass = theme.bass()[(beat as usize / 8) % 8];
        let dt = 0.78 - 0.127 * threat - 0.132 * boss;
        self.next_beat = self.clock + (dt * self.rate as f32).round() as u64;
        self.beat = self.beat.wrapping_add(1);
        // An open fifth with beating partials. Later phrases answer the
        // melody an octave lower, leaving silence for weather and tracks.
        if k.is_multiple_of(8) {
            for (i, h) in [0.5, 1., 1.004, 1.498, 2., 2.991].into_iter().enumerate() {
                let f = note(bass) * h;
                let gain = [0.041, 0.081, 0.036, 0.056, 0.049, 0.026][i];
                self.layer(
                    0.,
                    f,
                    f * (1. + 0.003 * (i as f32 - 2.)),
                    gain,
                    if i % 2 == 0 { -0.51 } else { 0.51 },
                    12.2,
                    1.86,
                    0.029,
                );
            }
        }
        let motif = theme.part()[k];
        let verse = (beat / 16) % 6;
        let sparse = matches!(verse, 2 | 5) && !matches!(theme, King | Dawn) && boss < 0.5;
        if motif != REST && (!sparse || k.is_multiple_of(4)) {
            let oct = if verse == 3 || verse == 5 { -12 } else { 0 };
            let f = note(bass + motif + oct);
            let pan = if k < 8 { -0.42 } else { 0.47 };
            match theme {
                Mere | Hearth | Dawn => {
                    let ratios = if theme == Mere { [1., 2.012, 3.73, 5.07] } else { [1., 2., 3.001, 4.011] };
                    for n in ratios {
                        self.layer(0., f * n, f * n * 0.994, 0.089 / (n * n), pan, 4.7, 0.017, 0.024);
                    }
                    if k.is_multiple_of(4) {
                        self.layer(dt * 1.5, f * 2., f * 2.003, 0.019, -pan, 3.71, 0.13, 0.05);
                    }
                }
                March => {
                    self.layer(0., f, f * 0.94, 0.083, pan, 2.9, 0.006, 0.15);
                    self.layer(0., f * 2.83, f * 2.76, 0.026, pan, 2.26, 0.003, 0.32);
                    self.layer(0., 0., 0., 0.105, -pan, 0.46, 0.003, 1.);
                }
                Thorn | Spine | King => {
                    let formants =
                        if theme == Thorn { [1., 2.003, 3., 4.002] } else { [0.997, 1.002, 2., 3.003] };
                    for h in formants {
                        self.layer(0., f * h * 0.984, f * h, 0.056 / h, pan, 4.81, 0.72, 0.076);
                    }
                }
            }
        }
        if threat > 0.03 {
            self.layer(0., 114., 33., 0.28 * threat, 0., 0.72, 0.006, 0.31);
            self.layer(0., 0., 0., 0.11 * threat, 0.13, 0.45, 0.011, 1.);
            if matches!(k % 4, 1 | 3) {
                self.layer(dt * 0.5, 122., 66., 0.11 * threat, -0.35, 0.36, 0.008, 0.46);
            }
        }
        if boss > 0.03 {
            let f = note(bass + if k % 4 == 3 { 7 } else { 0 });
            self.layer(dt * 0.5, f, f * 0.998, 0.118 * boss, 0.13, 0.68, 0.037, 0.12);
            self.layer(dt * 0.5, f * 2., f * 1.999, 0.076 * boss, -0.36, 0.47, 0.021, 0.29);
            if k.is_multiple_of(4) {
                self.layer(0., f * 2., f * 2., 0.135 * boss, 0., 4.11, 0.105, 0.033);
                self.layer(0., f * 2.414, f * 2.398, 0.054 * boss, 0.34, 4.01, 0.101, 0.011);
            }
        }
    }
}

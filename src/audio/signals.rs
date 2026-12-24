//! Playback for embedded attack and ability cues.
use super::Biome;
use crate::game::Class;

// The embedded WAV files are canonical 16-bit mono PCM. Validate the
// header at build time so playback never has to parse audio on the fly.
const RATE: u32 = 24_000;
const LIMIT: usize = 12;
type Samples = &'static [u8];

const fn samples(wav: Samples) -> Samples {
    const fn word(wav: Samples, i: usize) -> u32 {
        u32::from_le_bytes([wav[i], wav[i + 1], wav[i + 2], wav[i + 3]])
    }
    assert!(word(wav, 0) == u32::from_le_bytes(*b"RIFF"));
    assert!(word(wav, 8) == u32::from_le_bytes(*b"WAVE"));
    assert!(word(wav, 12) == u32::from_le_bytes(*b"fmt ") && word(wav, 16) == 16);
    assert!(word(wav, 20) == 0x0001_0001 && word(wav, 24) == RATE);
    assert!(word(wav, 32) == 0x0010_0002 && word(wav, 36) == u32::from_le_bytes(*b"data"));
    let pcm = wav.split_at(44).1;
    assert!(word(wav, 40) as usize == pcm.len() && pcm.len().is_multiple_of(2) && pcm.len() > 2);
    pcm
}

macro_rules! clip {
    ($name:literal) => {
        const { samples(include_bytes!(concat!("../../assets/signals/", $name, ".wav"))) }
    };
}

pub(super) fn windup(biome: Biome) -> Samples {
    use Biome::*;
    match biome {
        Lanternwood => clip!("lamp"),
        Bloodthorn => clip!("hart"),
        Whitebark => clip!("wraith"),
        Glassfall => clip!("prism"),
        Leviathan => clip!("keelhook"),
        Drowned => clip!("widow"),
        Basalt => clip!("slag"),
        Foundry => clip!("mill"),
        Bloom => clip!("spore"),
        Choir => clip!("hush"),
        Rookery => clip!("rook"),
        Marrow => clip!("leech"),
        Crown => clip!("herald"),
    }
}

pub(super) fn ability(class: Class) -> Samples {
    match class {
        Class::Soldier => clip!("rally"),
        Class::Marksman => clip!("calm"),
        Class::Engineer => clip!("sentry"),
    }
}

struct Clip {
    pcm: Samples,
    cursor: f64,
    gain: f32,
    pan: f32,
}

pub(super) struct Bank {
    active: Vec<Clip>,
    step: f64,
}

impl Bank {
    pub(super) fn new(rate: u32) -> Self {
        Self { active: Vec::with_capacity(LIMIT), step: RATE as f64 / rate as f64 }
    }

    pub(super) fn play(&mut self, pcm: Samples, gain: f32, pan: f32) {
        // Attenuate warnings more slowly than gunfire. The Prism eye
        // locks on from 95 metres away. Preserve the closest attackers.
        let gain = gain.sqrt() / 32768.;
        let clip = Clip { pcm, cursor: 0., gain, pan: pan.clamp(-1., 1.) * 0.69 };
        if self.active.len() < LIMIT {
            self.active.push(clip);
        } else if let Some(quietest) = self.active.iter_mut().min_by(|a, b| a.gain.total_cmp(&b.gain))
            && quietest.gain <= gain
        {
            *quietest = clip;
        }
    }

    pub(super) fn mix(&mut self, left: &mut f32, right: &mut f32) {
        self.active.retain_mut(|c| {
            let i = c.cursor as usize * 2;
            let Some(bytes) = c.pcm.get(i..i + 4) else { return false };
            let a = i16::from_le_bytes([bytes[0], bytes[1]]) as f32;
            let b = i16::from_le_bytes([bytes[2], bytes[3]]) as f32;
            let value = (a + (b - a) * c.cursor.fract() as f32) * c.gain;
            *left += value * (1. - c.pan);
            *right += value * (1. + c.pan);
            c.cursor += self.step;
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::BIOMES;

    #[test]
    fn warnings_play_during_the_windup_at_every_output_rate() {
        for area in BIOMES {
            let pcm = windup(area);
            let duration = pcm.len() as f64 / (2. * RATE as f64);
            assert!(duration <= area.foe().windup as f64, "{area:?}");
            for rate in [22050, 24000, 44100, 48000, 96000] {
                let mut bank = Bank::new(rate);
                bank.play(pcm, 1., 0.);
                let mut frames = 0;
                let mut first = None;
                while !bank.active.is_empty() {
                    let (mut left, mut right) = (0., 0.);
                    bank.mix(&mut left, &mut right);
                    if left.abs() > 0.015 {
                        first.get_or_insert(frames);
                    }
                    assert_eq!(left, right);
                    frames += 1;
                }
                assert!(first.unwrap() < rate / 10, "{area:?}");
                assert!((frames as f64 - duration * rate as f64).abs() <= 4.);
            }
        }
    }

    #[test]
    fn several_distant_hits_leave_room_for_a_close_one() {
        let mut bank = Bank::new(RATE);
        let pcm = windup(Biome::Crown);
        for _ in 0..40 {
            bank.play(pcm, 0.16, 1.);
        }
        bank.play(pcm, 1., 1.);
        bank.play(pcm, 0.01, 1.);
        assert_eq!(bank.active.len(), LIMIT);
        assert_eq!(bank.active.iter().filter(|c| c.gain == 1. / 32768.).count(), 1);
        assert!(bank.active.iter().all(|c| c.gain >= 0.4 / 32768.));
    }
}

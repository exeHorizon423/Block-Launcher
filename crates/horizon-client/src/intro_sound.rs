//! The BLOCK Launcher intro score: two minutes of music and effects
//! synthesised in code. There is no recording, no sample and no third-party
//! music, so there is nothing to license. It follows the six acts of the intro
//! picture (`volt_world::launcher_intro`): a night-sky drone with bell pings,
//! a riser and clock-like ticks while the cube is built, a boom and arpeggio
//! as it charges, a lightning crash, a dawn theme with a chord progression
//! (Am, F, C, G), a beat for the feature lines and a long final chord.
//!
//! The score is produced in blocks (`Synth::fill`), so playback can start at
//! once and never needs the whole two minutes in memory.
use std::f32::consts::TAU;

/// Sample rate of the generated audio (mono, 16-bit).
pub const SAMPLE_RATE: u32 = 22_050;
/// Length of the score in scene seconds: the length of the intro picture.
const SCENE_SECS: f32 = crate::volt_world::INTRO_SECS;

/// A tiny deterministic noise source (the same sound on every phone).
struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

fn span(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

/// Chords of the dawn theme, four notes each (Hz), and their bass notes.
const CHORDS: [([f32; 4], f32); 4] = [
    ([110.0, 164.81, 220.0, 261.63], 55.0),   // Am
    ([87.31, 130.81, 174.61, 261.63], 43.65), // F
    ([130.81, 196.0, 261.63, 329.63], 65.41), // C
    ([98.0, 146.83, 196.0, 293.66], 49.0),    // G
];
/// A minor pentatonic, for pings and the melody (Hz).
const PENTATONIC: [f32; 7] = [440.0, 523.25, 587.33, 659.25, 783.99, 880.0, 1046.5];
/// Seconds per chord from 56 s on.
const CHORD_SECS: f32 = 6.0;

/// The chord that sounds at scene time `u`: `(index, blend towards the next)`.
fn chord_at(u: f32) -> (usize, usize, f32) {
    if u < 56.0 {
        return (0, 0, 0.0);
    }
    let pos = (u - 56.0) / CHORD_SECS;
    let i = pos.floor() as usize;
    let blend = span(pos.fract(), 0.85, 1.0);
    (i % 4, (i + 1) % 4, blend)
}

/// A plucked or bell-like note: `age` seconds after its start.
fn bell(freq: f32, age: f32, decay: f32) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    let attack = (age * 400.0).min(1.0);
    ((TAU * freq * age).sin()
        + 0.35 * (TAU * freq * 2.0 * age).sin()
        + 0.12 * (TAU * freq * 3.01 * age).sin())
        * (-age * decay).exp()
        * attack
}

/// The score, produced a block at a time.
pub struct Synth {
    n: usize,
    noise: Noise,
    low1: f32,
    low2: f32,
    glide: f32,
    glide2: f32,
    tick_index: i32,
    tick_start: f32,
}

impl Default for Synth {
    fn default() -> Self {
        Self::new()
    }
}

impl Synth {
    pub fn new() -> Self {
        Self {
            n: 0,
            noise: Noise(0x0b10_c4e1),
            low1: 0.0,
            low2: 0.0,
            glide: 0.0,
            glide2: 0.0,
            tick_index: 0,
            tick_start: -10.0,
        }
    }

    /// Samples in the whole score.
    pub fn total_samples() -> usize {
        (SCENE_SECS * SAMPLE_RATE as f32) as usize
    }

    pub fn done(&self) -> bool {
        self.n >= Self::total_samples()
    }

    /// Appends the next `count` samples (fewer at the very end).
    pub fn fill(&mut self, out: &mut Vec<i16>, count: usize) {
        let end = (self.n + count).min(Self::total_samples());
        while self.n < end {
            let v = self.sample();
            out.push((v * i16::MAX as f32) as i16);
            self.n += 1;
        }
    }

    fn sample(&mut self) -> f32 {
        let dt = 1.0 / SAMPLE_RATE as f32;
        let u = self.n as f32 * dt;
        let mut s = 0.0f32;

        // The pad: a slow drone that swells, then follows the chords.
        let (a, b, blend) = chord_at(u);
        let pad_env = span(u, 0.0, 10.0)
            * (1.0 - span(u, 112.0, 120.0))
            * (0.55 + 0.45 * span(u, 30.0, 60.0));
        for i in 0..4 {
            let f = CHORDS[a].0[i] * (1.0 - blend) + CHORDS[b].0[i] * blend;
            let trem = 1.0 + 0.15 * (TAU * 0.13 * u + i as f32).sin();
            s += (TAU * f * u).sin() * 0.034 * trem * pad_env;
        }
        let bass = CHORDS[a].1 * (1.0 - blend) + CHORDS[b].1 * blend;
        s += (TAU * bass * u).sin() * 0.09 * pad_env;

        // Act I: bell pings in the night (4-32 s), every two seconds or so.
        if (4.0..34.0).contains(&u) {
            for k in 0..15 {
                let start = 4.0 + k as f32 * 2.0 + (k % 3) as f32 * 0.37;
                let f = PENTATONIC[(k * 3 + 1) % 7] * if k % 4 == 3 { 2.0 } else { 1.0 };
                s += bell(f, u - start, 2.2) * 0.04;
            }
        }
        // Act I: a whoosh of light gathering (8-16 s).
        let gather = span(u, 8.0, 16.0);
        if gather > 0.0 && gather < 1.0 {
            let k = 0.02 + 0.30 * gather * gather;
            let white = self.noise.next();
            self.low1 += k * (white - self.low1);
            self.low2 += k * (self.low1 - self.low2);
            s += self.low2 * 2.0 * gather.powf(1.6) * (1.0 - span(u, 15.0, 16.0));
        }

        // Act II: ticks that speed up while the pixels fly in, and a riser.
        if (15.0..34.0).contains(&u) {
            let pos = ((u - 15.0).powf(1.5) * 1.6) as i32;
            if pos != self.tick_index {
                self.tick_index = pos;
                self.tick_start = u;
            }
            let age = u - self.tick_start;
            if age < 0.05 {
                s += self.noise.next() * (-age * 120.0).exp() * 0.10;
            }
            let rise = span(u, 15.0, 34.0);
            let f = 110.0 * 4.0f32.powf(rise);
            self.glide = (self.glide + TAU * f * dt) % TAU;
            s += self.glide.sin() * 0.045 * rise * (1.0 - span(u, 33.0, 34.0));
        }

        // The cube lands (34 s): a deep boom and a shimmer.
        let boom = u - 34.0;
        if (0.0..2.0).contains(&boom) {
            let phase = TAU * (46.0 * boom + 10.0 * (1.0 - (-boom * 9.0).exp()));
            s += phase.sin() * (-boom * 3.5).exp() * 0.8 * (boom * 400.0).min(1.0);
            s += bell(1760.0, boom, 3.0) * 0.07 + bell(2349.3, boom, 3.0) * 0.05;
        }

        // Act III: an arpeggio while the cube charges (34-52 s).
        // Act IV-V: the same pattern under the theme (56-106 s).
        let arp_env = span(u, 34.0, 40.0) * (1.0 - span(u, 50.0, 52.0))
            + span(u, 56.0, 60.0) * (1.0 - span(u, 106.0, 112.0));
        if arp_env > 0.0 {
            let step = (u / 0.375).floor();
            let age = u - step * 0.375;
            let notes = CHORDS[a].0;
            let idx = [0usize, 1, 2, 3, 2, 1, 3, 2][(step as usize) % 8];
            let f = notes[idx] * 2.0;
            s += bell(f, age, 5.0) * 0.045 * arp_env;
        }

        // Before the strike: a rising noise sweep and a climbing tone (44-52 s).
        let charge = span(u, 44.0, 52.0);
        if charge > 0.0 && charge < 1.0 {
            let k = 0.03 + 0.28 * charge * charge;
            let white = self.noise.next();
            self.low1 += k * (white - self.low1);
            self.low2 += k * (self.low1 - self.low2);
            s += self.low2 * 2.0 * charge.powf(1.8);
            let f = 200.0 * 8.0f32.powf(charge);
            self.glide2 = (self.glide2 + TAU * f * dt) % TAU;
            s += self.glide2.sin() * 0.06 * charge;
        }

        // The lightning strike (52 s): boom, zap and a long crash.
        let hit = u - 52.0;
        if (0.0..4.0).contains(&hit) {
            let phase = TAU * (42.0 * hit + 12.0 * (1.0 - (-hit * 8.0).exp()));
            s += phase.sin() * (-hit * 2.6).exp() * 0.95 * (hit * 500.0).min(1.0);
            s += self.noise.next() * (-hit * 1.8).exp() * 0.30;
            for (f, amp) in [
                (1760.0, 0.16),
                (2349.3, 0.11),
                (3135.96, 0.08),
                (4186.0, 0.05),
            ] {
                s += (TAU * f * hit).sin() * amp * (-hit * 7.0).exp();
            }
        }

        // The title builds (56.5 s on): a bell for each letter.
        for i in 0..14 {
            let start = 56.5 + i as f32 * 0.12;
            let age = u - start;
            if (0.0..1.2).contains(&age) {
                s += bell(880.0 + i as f32 * 38.0, age, 6.0) * 0.05;
            }
        }
        // The title's light sweeps (66, 78, 90, 102 s): a rising shimmer.
        for start in [66.0f32, 78.0, 90.0, 102.0] {
            let sweep = span(u, start, start + 1.4);
            if sweep > 0.0 && sweep < 1.0 {
                let f = 900.0 + 2600.0 * sweep * sweep;
                let env = (sweep * std::f32::consts::PI).sin();
                s += (TAU * f * u).sin() * 0.04 * env + self.noise.next() * 0.01 * env;
            }
        }

        // The dawn theme (66-106 s): a melody of bells, one note every 0.75 s.
        let theme_env = span(u, 66.0, 72.0) * (1.0 - span(u, 104.0, 110.0));
        if theme_env > 0.0 {
            let step = ((u - 66.0) / 0.75).floor();
            let age = u - 66.0 - step * 0.75;
            let line = [3usize, 5, 4, 3, 2, 1, 2, 3, 3, 4, 5, 4, 2, 1, 0, 2];
            let f = PENTATONIC[line[(step as usize) % 16]];
            s += bell(f, age, 2.4) * 0.06 * theme_env;
        }

        // Act V (84-106 s): a soft beat under the feature lines.
        let beat_env = span(u, 84.0, 86.0) * (1.0 - span(u, 104.0, 106.0));
        if beat_env > 0.0 {
            let k = (u - 84.0) % 0.6;
            let kick =
                (TAU * (45.0 + 80.0 * (-k * 30.0).exp()) * k).sin() * (-k * 14.0).exp() * 0.32;
            let h = (u - 84.0 + 0.3) % 0.6;
            let hat = self.noise.next() * (-h * 90.0).exp() * 0.05;
            s += (kick + hat) * beat_env;
        }

        // The finale (106 s): a wide chord that rings out, and a shimmer.
        let fin = u - 106.0;
        if fin >= 0.0 {
            for f in [220.0f32, 329.63, 440.0, 554.37, 659.25, 880.0] {
                s += (TAU * f * fin).sin() * 0.05 * (-fin * 0.18).exp() * (fin * 3.0).min(1.0);
            }
            s += bell(2093.0, fin, 1.2) * 0.04;
        }

        // The last three seconds fade out, and a soft limiter keeps it clean.
        let tail = 1.0 - span(u, SCENE_SECS - 3.0, SCENE_SECS);
        (s * tail * 1.1).tanh() * 0.9
    }
}

/// The whole score at once (tests and the preview file).
pub fn synth() -> Vec<i16> {
    let mut synth = Synth::new();
    let mut out = Vec::with_capacity(Synth::total_samples());
    synth.fill(&mut out, Synth::total_samples());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(slice: &[i16]) -> f32 {
        (slice.iter().map(|&v| (v as f32).powi(2)).sum::<f32>() / slice.len() as f32).sqrt()
    }

    #[test]
    fn the_score_has_the_length_of_the_intro_and_is_not_clipped() {
        let pcm = synth();
        assert_eq!(
            pcm.len(),
            (crate::volt_world::INTRO_SECS * SAMPLE_RATE as f32) as usize
        );
        let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap();
        assert!(peak > 8_000, "too quiet: {peak}");
        assert!(peak < 31_000, "too loud: {peak}");
        // It starts and ends gently: no click.
        assert!(pcm[..16].iter().all(|v| v.unsigned_abs() < 1_500));
        assert!(
            pcm[pcm.len() - 8..]
                .iter()
                .all(|v| v.unsigned_abs() < 1_500)
        );
    }

    #[test]
    fn every_act_is_audible_and_the_strike_is_the_loudest_moment() {
        let pcm = synth();
        let at = |from: f32, to: f32| {
            let (a, b) = (
                (from * SAMPLE_RATE as f32) as usize,
                (to * SAMPLE_RATE as f32) as usize,
            );
            rms(&pcm[a..b])
        };
        for (name, from, to) in [
            ("night", 6.0, 12.0),
            ("assembly", 20.0, 30.0),
            ("charge", 38.0, 48.0),
            ("dawn", 70.0, 80.0),
            ("features", 90.0, 100.0),
            ("finale", 107.0, 114.0),
        ] {
            assert!(at(from, to) > 250.0, "{name} is silent: {}", at(from, to));
        }
        assert!(at(52.0, 53.0) > at(20.0, 21.0), "the strike must stand out");
        assert!(at(52.0, 53.0) > at(75.0, 76.0));
    }

    #[test]
    fn blocks_join_without_a_seam_and_match_the_whole_score() {
        let whole = synth();
        let mut synth = Synth::new();
        let mut out = Vec::new();
        while !synth.done() {
            synth.fill(&mut out, 4096);
        }
        assert_eq!(out, whole);
    }

    /// `BLOCK_INTRO_WAV=/path/intro.wav cargo test -- --ignored write_a_preview_wav`
    /// writes the score to a file so it can be listened to on a computer.
    #[test]
    #[ignore]
    fn write_a_preview_wav() {
        let Ok(path) = std::env::var("BLOCK_INTRO_WAV") else {
            return;
        };
        let pcm = synth();
        let data = (pcm.len() * 2) as u32;
        let mut out = Vec::new();
        out.extend(b"RIFF");
        out.extend((36 + data).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(SAMPLE_RATE.to_le_bytes());
        out.extend((SAMPLE_RATE * 2).to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(data.to_le_bytes());
        for v in pcm {
            out.extend(v.to_le_bytes());
        }
        std::fs::write(path, out).unwrap();
    }
}

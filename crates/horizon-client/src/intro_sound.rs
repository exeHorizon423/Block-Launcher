//! The BLOCK Launcher intro sound, synthesised in code: no recording, no
//! sample and no third-party music, so there is nothing to license. It
//! follows the intro picture (`volt_world::launcher_intro`): a rising whoosh as
//! the particles gather, a deep boom as the cube lands, a bright zap for the
//! bolt, soft ticks as the title builds, a sweep over it and a warm closing
//! chord.
use std::f32::consts::TAU;

/// Sample rate of the generated audio (mono, 16-bit).
pub const SAMPLE_RATE: u32 = 22_050;
/// Length of the intro the sound is written for, in scene seconds.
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

/// Mono 16-bit samples for an intro that lasts `total` seconds (the full
/// intro is `INTRO_SECS`, the one after the game a faster version).
pub fn synth(total: f32) -> Vec<i16> {
    let total = total.max(0.5);
    let count = (total * SAMPLE_RATE as f32) as usize;
    let mut noise = Noise(0x0b10_c4e1);
    let (mut low1, mut low2) = (0.0f32, 0.0f32);
    let chord = [220.0f32, 329.63, 440.0, 554.37];
    let mut out = Vec::with_capacity(count);
    for n in 0..count {
        let real = n as f32 / SAMPLE_RATE as f32;
        // Scene time: the same moments as the picture, faster when `total` is short.
        let u = real / total * SCENE_SECS;
        let scale = total / SCENE_SECS;
        let mut s = 0.0f32;

        // 0.0-0.95: a whoosh of noise whose brightness and loudness rise.
        let rise = span(u, 0.0, 0.95);
        if rise > 0.0 && rise < 1.0 {
            let coefficient = 0.02 + 0.30 * rise * rise;
            let white = noise.next();
            low1 += coefficient * (white - low1);
            low2 += coefficient * (low1 - low2);
            s += low2 * 2.2 * rise.powf(1.6) * (1.0 - span(u, 0.85, 0.95));
        }

        // 0.75-1.6: the cube lands: a deep boom with a falling pitch.
        let boom = u - 0.75;
        if (0.0..0.85).contains(&boom) {
            let tt = boom * scale;
            // Phase of a sine whose pitch falls from about 136 Hz to 46 Hz.
            let phase = TAU * (46.0 * tt + 10.0 * (1.0 - (-boom * 9.0).exp()) / scale);
            s += phase.sin() * (-boom * 4.2).exp() * 0.85 * span(boom, 0.0, 0.01);
        }

        // 1.2-1.7: the bolt zaps: three bright partials that fade quickly.
        let zap = u - 1.2;
        if (0.0..0.5).contains(&zap) {
            let tt = zap * scale;
            let env = (-zap * 9.0).exp() * span(zap, 0.0, 0.004);
            for (f, a) in [(1760.0, 0.16), (2349.3, 0.11), (3135.96, 0.07)] {
                s += (TAU * f * tt).sin() * a * env;
            }
        }

        // 1.35-2.0: one soft tick per letter of "BLOCK LAUNCHER".
        for letter in 0..14 {
            let start = 1.35 + letter as f32 * 0.045;
            let tick = u - start;
            if (0.0..0.09).contains(&tick) {
                let tt = tick * scale;
                let f = 880.0 + letter as f32 * 38.0;
                s += (TAU * f * tt).sin() * (-tick * 55.0).exp() * 0.09 * span(tick, 0.0, 0.002);
            }
        }

        // 1.95-2.45: a light sweeps over the title: a short rising shimmer.
        let sweep = span(u, 1.95, 2.45);
        if sweep > 0.0 && sweep < 1.0 {
            let f = 900.0 + 2600.0 * sweep * sweep;
            let env = (sweep * std::f32::consts::PI).sin();
            s += (TAU * f * real).sin() * 0.06 * env + noise.next() * 0.015 * env;
        }

        // 1.9-2.8: a warm chord settles under the subtitle.
        let swell = span(u, 1.9, 2.3);
        if swell > 0.0 {
            let release = 1.0 - span(u, 2.35, SCENE_SECS);
            for (i, f) in chord.iter().enumerate() {
                let drift = 1.0 + 0.0008 * (i as f32 - 1.5);
                s += (TAU * f * drift * real).sin() * 0.055 * swell * release;
            }
        }

        // A short fade at the very end, then a soft limiter.
        let tail = 1.0 - span(real, total - 0.12, total);
        let v = (s * tail * 1.15).tanh() * 0.9;
        out.push((v * i16::MAX as f32) as i16);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_has_the_length_of_the_intro_and_is_not_silent_or_clipped() {
        for total in [
            crate::volt_world::INTRO_SECS,
            crate::volt_world::INTRO_RETURN_SECS,
        ] {
            let pcm = synth(total);
            assert_eq!(pcm.len(), (total * SAMPLE_RATE as f32) as usize);
            let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!(peak > 6_000, "too quiet: {peak}");
            assert!(peak < 31_000, "too loud: {peak}");
            // It starts and ends gently: no click.
            assert!(pcm[..16].iter().all(|v| v.unsigned_abs() < 1_500));
            assert!(
                pcm[pcm.len() - 8..]
                    .iter()
                    .all(|v| v.unsigned_abs() < 1_500)
            );
        }
    }

    #[test]
    fn the_sound_is_the_same_every_time() {
        assert_eq!(synth(2.0), synth(2.0));
    }

    /// `BLOCK_INTRO_WAV=/path/intro.wav cargo test -- --ignored write_a_preview_wav`
    /// writes the sound to a file so it can be listened to on a computer.
    #[test]
    #[ignore]
    fn write_a_preview_wav() {
        let Ok(path) = std::env::var("BLOCK_INTRO_WAV") else {
            return;
        };
        let pcm = synth(crate::volt_world::INTRO_SECS);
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

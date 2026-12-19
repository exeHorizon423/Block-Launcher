//! Decodes the bundled intro track (an MP3 shipped unmodified inside the app) to PCM.
//!
//! The track plays through the same Android `AudioTrack` path as the built-in score,
//! so it does not depend on files in the cache or on Android's `MediaPlayer`.

use std::io::Cursor;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Decoded audio: interleaved 16-bit samples.
pub struct Pcm {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

impl Pcm {
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / (self.rate as f32 * self.channels.max(1) as f32)
    }
}

/// Decodes a whole MP3. Returns `None` for empty or unreadable data.
pub fn decode_mp3(bytes: &[u8]) -> Option<Pcm> {
    if bytes.len() < 1024 {
        return None;
    }
    let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;
    let mut format = probed.format;
    let track = format.default_track()?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .ok()?;
    let mut out = Pcm {
        rate: track.codec_params.sample_rate.unwrap_or(44_100),
        channels: track
            .codec_params
            .channels
            .map(|c| c.count() as u16)
            .unwrap_or(2),
        samples: Vec::new(),
    };
    let mut buffer: Option<SampleBuffer<i16>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(_)) | Err(Error::ResetRequired) => break,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let buf = buffer.get_or_insert_with(|| {
                    SampleBuffer::<i16>::new(decoded.capacity() as u64, spec)
                });
                buf.copy_interleaved_ref(decoded);
                out.rate = spec.rate;
                out.channels = spec.channels.count() as u16;
                out.samples.extend_from_slice(buf.samples());
            }
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    (!out.samples.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_intro_link_decodes_to_its_full_length() {
        // The MP3 is not part of the repository: point BLOCK_TEST_TRACK at a copy to run this.
        let Some(path) = std::env::var_os("BLOCK_TEST_TRACK") else {
            return;
        };
        let bytes = std::fs::read(path).expect("read the test track");
        let pcm = decode_mp3(&bytes).expect("the MP3 decodes");
        assert_eq!(pcm.rate, 44_100);
        assert_eq!(pcm.channels, 2);
        assert!(
            (40.5..41.6).contains(&pcm.seconds()),
            "length {}",
            pcm.seconds()
        );
        let peak = pcm.samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 3_000, "peak {peak}");
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(decode_mp3(&[0u8; 4096]).is_none());
        assert!(decode_mp3(&[]).is_none());
    }
}

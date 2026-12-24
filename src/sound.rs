//! The "ding" at the end of a copy: synthesised here as an in-memory WAV, so there is no audio file
//! (and it is not the original X-Copy sample).

use std::f32::consts::TAU;

const RATE: u32 = 22_050;
const SND_MEMORY: u32 = 0x0004;
const SND_NODEFAULT: u32 = 0x0002;

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(sound: *const u8, module: isize, flags: u32) -> i32;
}

/// Plays the chime (or the low failure tone) and returns when it is over: call it off the GUI thread.
pub fn play(ok: bool) {
    let wav = wav(&if ok { chime() } else { low_tone() });
    // Synchronous on purpose: the buffer must stay alive while it plays.
    unsafe { PlaySoundW(wav.as_ptr(), 0, SND_MEMORY | SND_NODEFAULT) };
}

/// Sums decaying sine partials `(frequency, level, decay per second)`; the levels must add up to 1 or less.
fn strike(seconds: f32, partials: &[(f32, f32, f32)]) -> Vec<i16> {
    let n = (seconds * RATE as f32) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let sum: f32 = partials.iter().map(|&(f, a, d)| a * (-d * t).exp() * (TAU * f * t).sin()).sum();
            // Short fades at both ends avoid clicks.
            let fade = (t / 0.002).min((seconds - t) / 0.02).clamp(0.0, 1.0);
            (sum * fade * 0.6 * i16::MAX as f32) as i16
        })
        .collect()
}

/// A small struck bell: the upper partials are inharmonic and die first.
fn chime() -> Vec<i16> {
    strike(1.1, &[(1568.0, 0.6, 4.5), (1568.0 * 2.76, 0.25, 9.0), (1568.0 * 5.4, 0.1, 18.0)])
}

/// Two low notes going down.
fn low_tone() -> Vec<i16> {
    let note = |f: f32, secs| strike(secs, &[(f, 0.6, 5.0), (f * 2.0, 0.25, 6.0), (f * 3.0, 0.15, 8.0)]);
    [note(330.0, 0.25), note(247.0, 0.6)].concat()
}

/// Wraps 16-bit mono samples in a WAV header.
fn wav(samples: &[i16]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + data as usize);
    w.extend(b"RIFF");
    w.extend((36 + data).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes()); // PCM
    w.extend(1u16.to_le_bytes()); // mono
    w.extend(RATE.to_le_bytes());
    w.extend((RATE * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(data.to_le_bytes());
    w.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_the_data() {
        for samples in [chime(), low_tone()] {
            let w = wav(&samples);
            assert_eq!(w.len(), 44 + samples.len() * 2);
            assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
            assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, samples.len() * 2);
            assert!(samples.iter().any(|s| s.unsigned_abs() > 5_000), "audible");
        }
    }

    /// Needs a sound card: `cargo test -- --ignored plays`.
    #[test]
    #[ignore]
    fn plays() {
        for samples in [chime(), low_tone()] {
            let w = wav(&samples);
            assert_ne!(unsafe { PlaySoundW(w.as_ptr(), 0, SND_MEMORY | SND_NODEFAULT) }, 0);
        }
    }
}

//! Pitch-shifted copies of a 16-bit PCM WAV: Macroquad's audio has no playback rate, so a rising
//! pickup chime is a handful of resampled files made once at load.

/// The playback rate that raises a sound by `semitones`.
pub(crate) fn rate_of(semitones: i32) -> f64 {
    2f64.powf(f64::from(semitones) / 12.0)
}

/// `wav` replayed `semitones` higher (faster and shorter, as a tape would), as a new WAV file; `None`
/// when it is not a 16-bit PCM WAV.
pub(crate) fn pitched_wav(wav: &[u8], semitones: i32) -> Option<Vec<u8>> {
    if wav.get(..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut channels, mut rate, mut bits, mut data) = (0usize, 0u32, 0u16, None);
    let mut at = 12;
    while at + 8 <= wav.len() {
        let size = u32::from_le_bytes(wav[at + 4..at + 8].try_into().ok()?) as usize;
        let body = wav.get(at + 8..(at + 8 + size).min(wav.len()))?;
        match &wav[at..at + 4] {
            b"fmt " if body.len() >= 16 => {
                channels = usize::from(u16::from_le_bytes(body[2..4].try_into().ok()?));
                rate = u32::from_le_bytes(body[4..8].try_into().ok()?);
                bits = u16::from_le_bytes(body[14..16].try_into().ok()?);
            }
            b"data" => data = Some(body),
            _ => {}
        }
        at += 8 + size + (size & 1);
    }
    let data = data?;
    if bits != 16 || channels == 0 || rate == 0 {
        return None;
    }
    let samples: Vec<i16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| i16::from_le_bytes(*pair))
        .collect();
    let frames = samples.len() / channels;
    let step = rate_of(semitones);
    let out_frames = (frames as f64 / step).floor() as usize;
    let mut out = Vec::with_capacity(out_frames * channels * 2);
    for frame in 0..out_frames {
        let position = frame as f64 * step;
        let (i, t) = (position.floor() as usize, position.fract());
        for channel in 0..channels {
            let a = f64::from(samples[i * channels + channel]);
            let b = samples
                .get((i + 1) * channels + channel)
                .map_or(a, |next| f64::from(*next));
            out.extend_from_slice(&((a + (b - a) * t).round() as i16).to_le_bytes());
        }
    }
    let mut file = Vec::with_capacity(44 + out.len());
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + out.len() as u32).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&(channels as u16).to_le_bytes());
    file.extend_from_slice(&rate.to_le_bytes());
    file.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    file.extend_from_slice(&(channels as u16 * 2).to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(out.len() as u32).to_le_bytes());
    file.extend_from_slice(&out);
    Some(file)
}

#[cfg(test)]
#[path = "pitch.test.rs"]
mod tests;

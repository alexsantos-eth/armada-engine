use super::*;

fn wav(frames: usize) -> Vec<u8> {
    let data: Vec<u8> = (0..frames * 2)
        .flat_map(|i| ((i as i16) * 10).to_le_bytes())
        .collect();
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&48_000u32.to_le_bytes());
    file.extend_from_slice(&192_000u32.to_le_bytes());
    file.extend_from_slice(&4u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.extend_from_slice(&data);
    file
}

#[test]
fn an_octave_up_halves_the_length() {
    let up = pitched_wav(&wav(1000), 12).unwrap();
    assert_eq!(up.len(), 44 + 500 * 4);
    assert_eq!(&up[..4], b"RIFF");
}

#[test]
fn no_shift_keeps_the_samples() {
    let source = wav(100);
    assert_eq!(pitched_wav(&source, 0).unwrap()[44..], source[44..]);
}

#[test]
fn what_is_not_a_wav_is_refused() {
    assert!(pitched_wav(b"nope", 3).is_none());
    assert!(pitched_wav(&[], 3).is_none());
}

#[test]
fn rate_doubles_every_octave() {
    assert!((rate_of(12) - 2.0).abs() < 1e-9);
    assert!((rate_of(-12) - 0.5).abs() < 1e-9);
}

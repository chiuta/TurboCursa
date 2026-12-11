//! Partitura: music and road are one thing.
//!
//! * `stage_from_melody` turns a melody written as note names ("C4 E4 G4 E4 …") into a stage: the
//!   contour of the tune becomes the contour of the road (high notes = right bends, low = left),
//!   the pitch range sets the hills, the average pitch picks the landscapes, the length of the
//!   tune sets the length of the stage.
//! * `road_notes` reads a stage back as a melody: one note per stretch of road, higher for right
//!   bends and lower for left, and `midi` writes it as a Standard MIDI File any player can open.
use crate::share::StageCode;
use crate::track::Track;

/// "C4", "F#3", "Bb5" -> MIDI note number (C4 = 60). `None` for anything else.
pub fn parse_note(t: &str) -> Option<u8> {
    let b = t.as_bytes();
    let base = match b.first()?.to_ascii_uppercase() {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let mut i = 1;
    let mut semis = base;
    match b.get(i) {
        Some(b'#') => {
            semis += 1;
            i += 1;
        }
        Some(b'b') => {
            semis -= 1;
            i += 1;
        }
        _ => {}
    }
    let oct: i32 = std::str::from_utf8(b.get(i..)?).ok()?.parse().ok()?;
    if !(0..=9).contains(&oct) {
        return None;
    }
    let n = (oct + 1) * 12 + semis;
    (0..=127).contains(&n).then_some(n as u8)
}

/// All notes of a text, ignoring anything that is not a note (at most 400).
pub fn parse_melody(text: &str) -> Vec<u8> {
    text.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '-')
        .filter_map(parse_note)
        .take(400)
        .collect()
}

/// A stage whose road follows the tune. `None` when the text holds fewer than two notes.
pub fn stage_from_melody(text: &str) -> Option<StageCode> {
    let m = parse_melody(text);
    if m.len() < 2 {
        return None;
    }
    let lo = *m.iter().min()? as u32;
    let hi = *m.iter().max()? as u32;
    let mean = m.iter().map(|n| *n as u32).sum::<u32>() / m.len() as u32;
    // contour: a hash of the up/down/stay steps, so the same tune always gives the same road
    let mut h = 0x9E37_79B9u64;
    for w in m.windows(2) {
        let step = (w[1] as i32 - w[0] as i32).signum() + 1;
        h = h.rotate_left(5) ^ (step as u64 + 1);
        h = h.wrapping_mul(0x100_0000_01B3);
    }
    let mut c = StageCode {
        seed: (h ^ (h >> 32)) as u32,
        ..StageCode::default()
    };
    for q in 0..4 {
        c.layout.biomes[q] = ((mean + q as u32 * 5 + (hi - lo)) % crate::NB as u32) as u8;
    }
    c.layout.twist = ((hi - lo) / 6).clamp(1, 3) as u8;
    c.layout.hills = ((hi - lo) / 9).clamp(0, 3) as u8;
    c.layout.length = match m.len() {
        0..=8 => 0,
        9..=24 => 1,
        _ => 2,
    };
    c.time = (lo % 4) as u8;
    Some(c.sanitized())
}

/// One note per stretch of road: the stage's bends as a melody around middle C
/// (right bends rise, left bends fall, straights stay on C4 and a pause is not needed).
pub fn road_notes(t: &Track, max: usize) -> Vec<u8> {
    let step = (t.segs.len() / max.max(1)).max(1);
    t.segs
        .chunks(step)
        .take(max)
        .map(|ch| {
            let c = ch.iter().map(|s| s.curve).sum::<f32>() / ch.len() as f32;
            (60.0 + (c * 2.0).round().clamp(-14.0, 14.0)) as u8
        })
        .collect()
}

/// A Standard MIDI File (format 0, one track, piano) playing `notes` as quarter notes at 120 bpm.
pub fn midi(notes: &[u8]) -> Vec<u8> {
    let mut trk: Vec<u8> = vec![0, 0xC0, 0]; // program change: acoustic grand piano
    for n in notes {
        let n = (*n).min(127);
        trk.extend([0, 0x90, n, 80]); // note on
        trk.extend([0x83, 0x60, 0x80, n, 0]); // 480 ticks later: note off
    }
    trk.extend([0, 0xFF, 0x2F, 0]);
    let mut f = Vec::new();
    f.extend(b"MThd");
    f.extend([0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0]); // format 0, 1 track, 480 ticks per quarter
    f.extend(b"MTrk");
    f.extend((trk.len() as u32).to_be_bytes());
    f.extend(trk);
    f
}

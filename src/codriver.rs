//! Voice co-driver: rally-style pace notes read off the road ahead ("right 3 long, tightens").
//! Pure text so it can be spoken by any voice (the web build uses the browser's speech
//! synthesis, in the player's language) and checked in tests.
use crate::game::Game;
use crate::i18n::Lang;
use crate::track::SEG_LEN;

/// Curves flatter than this are not called.
const MIN: f32 = 1.2;

/// 1 = hairpin … 6 = a bend you can take flat out.
pub fn severity(curve: f32) -> u8 {
    let c = curve.abs();
    if c >= 5.0 {
        1
    } else if c >= 3.8 {
        2
    } else if c >= 2.8 {
        3
    } else if c >= 2.0 {
        4
    } else if c >= 1.5 {
        5
    } else {
        6
    }
}

/// A bend found ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    /// absolute segment index where the bend starts
    pub at: usize,
    pub right: bool,
    pub sev: u8,
    pub long: bool,
    pub tightens: bool,
}

const W: [[&str; 5]; 8] = [
    // left, right, hairpin, long, tightens
    ["left", "right", "hairpin", "long", "tightens"],
    ["stânga", "dreapta", "ac de păr", "lung", "se strânge"],
    ["gauche", "droite", "épingle", "long", "se resserre"],
    ["sinistra", "destra", "tornante", "lungo", "si stringe"],
    ["izquierda", "derecha", "horquilla", "largo", "se cierra"],
    ["esquerda", "direita", "gancho", "longo", "fecha"],
    ["links", "rechts", "Haarnadel", "lang", "enger"],
    ["balra", "jobbra", "hajtű", "hosszú", "szűkül"],
];

/// The spoken form of a call.
pub fn say(l: Lang, c: &Call) -> String {
    let w = &W[l as usize];
    let dir = if c.right { w[1] } else { w[0] };
    let mut s = if c.sev == 1 {
        format!("{} {}", w[2], dir)
    } else {
        format!("{} {}", dir, c.sev)
    };
    if c.long {
        s += &format!(" {}", w[3]);
    }
    if c.tightens {
        s += &format!(", {}", w[4]);
    }
    s
}

/// The first bend that starts within `lead` segments after segment `from`.
pub fn find(g: &Game, from: usize, lead: usize) -> Option<Call> {
    let n = g.track.segs.len();
    let cv = |i: usize| g.track.segs[i % n].curve;
    let mut i = from.max(1);
    while i < from + lead {
        let c = cv(i);
        let entry = c.abs() >= MIN && (cv(i - 1).abs() < MIN || cv(i - 1).signum() != c.signum());
        if entry {
            let sign = c.signum();
            let mut len = 0;
            let mut peak = 0.0f32;
            let mut peak_at = 0;
            while len < 400 && cv(i + len).abs() >= MIN && cv(i + len).signum() == sign {
                if cv(i + len).abs() > peak {
                    peak = cv(i + len).abs();
                    peak_at = len;
                }
                len += 1;
            }
            let first = cv(i).abs();
            let tightens = len > 20 && peak_at * 3 > len * 2 && peak > first + 1.0;
            return Some(Call {
                at: i,
                right: sign > 0.0,
                sev: severity(peak),
                long: len > 60,
                tightens,
            });
        }
        i += 1;
    }
    None
}

/// Remembers what was already said so every bend is called once, just before it.
#[derive(Default, Clone, Debug)]
pub struct CoDriver {
    last: Option<usize>,
    pos: f32,
}

impl CoDriver {
    pub fn new() -> CoDriver {
        CoDriver {
            last: None,
            pos: 0.0,
        }
    }

    /// The call to speak now, if any: a bend that starts about 2.5 s ahead at the current speed
    /// (at least 6 segments) and has not been called yet.
    pub fn next(&mut self, g: &Game) -> Option<Call> {
        if g.pos + 1.0 < self.pos {
            self.last = None; // a new stage or lap: start calling afresh
        }
        self.pos = g.pos;
        let cur = (g.pos / SEG_LEN) as usize;
        let lead = ((g.speed * 2.5 / SEG_LEN) as usize).clamp(6, 90);
        let c = find(g, cur + 1, lead)?;
        if self.last.is_some_and(|l| c.at <= l) {
            return None;
        }
        self.last = Some(c.at);
        Some(c)
    }
}

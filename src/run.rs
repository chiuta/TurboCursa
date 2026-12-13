//! Recorded runs: a run is the stage code plus the buttons held at every fixed step of 1/60 s.
//! Replaying the buttons on the same stage reproduces the run, so a result can be checked by
//! anybody (`turbo --verify`), filmed afterwards (`turbo --film`) or handed on (relay).
//!
//! Text form: `TCR1;<stage code>;<buttons, run-length coded>;<check>`.
use crate::game::{Game, Input, State};
use crate::share::StageCode;

/// The fixed simulation step of a recorded run.
pub const DT: f32 = 1.0 / 60.0;
/// Longest recorded run: twenty minutes.
pub const MAX_STEPS: usize = 60 * 60 * 20;
const ALPHA: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdef";

fn bits(i: &Input) -> u8 {
    i.left as u8
        | (i.right as u8) << 1
        | (i.accel as u8) << 2
        | (i.brake as u8) << 3
        | (i.turbo as u8) << 4
}

pub fn input(b: u8) -> Input {
    Input {
        left: b & 1 != 0,
        right: b & 2 != 0,
        accel: b & 4 != 0,
        brake: b & 8 != 0,
        turbo: b & 16 != 0,
    }
}

fn check(s: &str) -> u32 {
    let h = s.bytes().fold(0x7C21u64, |a, b| {
        crate::career::splitmix(a ^ (b as u64 + 0x9E37))
    });
    (h & 0xFFFF_FFFF) as u32
}

/// What a replay ends with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub finished: bool,
    /// seconds on the stage clock when the run ended
    pub secs: f32,
    pub score: u32,
    /// distance covered along the road
    pub dist: f32,
    pub steps: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub stage: StageCode,
    /// one byte per step, five button bits
    pub steps: Vec<u8>,
}

impl Run {
    pub fn new(stage: StageCode) -> Run {
        Run {
            stage: stage.sanitized(),
            steps: Vec::new(),
        }
    }

    /// The game a recorded run starts from: exactly what the stage code describes, nothing else
    /// (no rank scaling, no assists), so everybody replays the same thing.
    pub fn game(&self) -> Game {
        self.stage.game()
    }

    /// Records one step; `false` once the run is full.
    pub fn push(&mut self, i: &Input) -> bool {
        if self.steps.len() >= MAX_STEPS {
            return false;
        }
        self.steps.push(bits(i));
        true
    }

    pub fn encode(&self) -> String {
        let mut body = String::new();
        let mut k = 0;
        while k < self.steps.len() {
            let v = self.steps[k] & 31;
            let mut n = 1;
            while k + n < self.steps.len() && self.steps[k + n] & 31 == v {
                n += 1;
            }
            body.push(ALPHA[v as usize] as char);
            if n > 1 {
                body.push_str(&n.to_string());
            }
            k += n;
        }
        let head = format!("TCR1;{};{}", self.stage.encode(), body);
        format!("{head};{:08X}", check(&head))
    }

    pub fn decode(s: &str) -> Option<Run> {
        let s = s.trim();
        if s.len() > 2_000_000 {
            return None;
        }
        let (head, chk) = s.rsplit_once(';')?;
        if u32::from_str_radix(chk, 16).ok()? != check(head) {
            return None;
        }
        let mut parts = head.split(';');
        if parts.next()? != "TCR1" {
            return None;
        }
        let stage = StageCode::decode(parts.next()?)?;
        let body = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        let mut steps = Vec::new();
        let b = body.as_bytes();
        let mut k = 0;
        while k < b.len() {
            let v = ALPHA.iter().position(|c| *c == b[k])? as u8;
            k += 1;
            let st = k;
            while k < b.len() && b[k].is_ascii_digit() {
                k += 1;
            }
            let n: usize = if k > st { body[st..k].parse().ok()? } else { 1 };
            if n == 0 || n > MAX_STEPS || steps.len() + n > MAX_STEPS {
                return None;
            }
            steps.extend(std::iter::repeat_n(v, n));
        }
        Some(Run { stage, steps })
    }

    /// Replays the run, calling `each(game, step)` after every step. Stops when the stage ends.
    pub fn replay_with(&self, mut each: impl FnMut(&Game, usize)) -> Outcome {
        let mut g = self.game();
        let mut n = 0;
        for b in &self.steps {
            if g.state != State::Playing {
                break;
            }
            g.update(DT, &input(*b));
            n += 1;
            each(&g, n);
        }
        Outcome {
            finished: g.state == State::Finished,
            secs: g.elapsed,
            score: g.score,
            dist: g.pos,
            steps: n,
        }
    }

    pub fn replay(&self) -> Outcome {
        self.replay_with(|_, _| {})
    }
}

/// Film cameras for a replay: (sideways offset, height offset) at time `t`, moving smoothly
/// through a fixed cycle of shots (chase, low left, low centre, low right, three-quarter); the moves stay small because the
/// camera sits close behind the car and a wide move would lose it.
pub fn film_camera(t: f32) -> (f32, f32) {
    const SHOTS: [(f32, f32); 5] = [
        (0.0, 0.0),
        (-0.32, -300.0),
        (0.0, -450.0),
        (0.32, -300.0),
        (0.15, -150.0),
    ];
    const HOLD: f32 = 4.0;
    const BLEND: f32 = 1.2;
    let t = t.max(0.0);
    let k = (t / HOLD) as usize;
    let f = t - k as f32 * HOLD;
    let a = SHOTS[k % SHOTS.len()];
    let b = SHOTS[(k + 1) % SHOTS.len()];
    let u = ((f - (HOLD - BLEND)) / BLEND).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// One film frame: the game as it is, seen from the film camera, without the HUD.
pub fn film_frame(g: &Game, t: f32, fb: &mut [u32], w: usize, h: usize) {
    let mut v = g.clone();
    let (dx, dy) = film_camera(t);
    v.photo = true;
    v.photo_hud = false;
    v.photo_dx = dx;
    v.photo_dy = dy;
    crate::render::render_view(&v, fb, w, h);
}

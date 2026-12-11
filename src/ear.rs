//! Race by ear: everything a blind driver needs, as sound cues.
//! `cue` turns the car's position on the road into a stereo pan and a pitch: the tone sits on the
//! side the road centre lies on, rises in pitch with speed, and turns into a rapid buzz when the
//! car nears the edge. Together with the co-driver's spoken calls the stage can be driven with the
//! screen off.
use crate::game::Game;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// -1 (left ear) … 1 (right ear): where the middle of the road is, relative to the car
    pub pan: f32,
    /// tone frequency in hertz
    pub hz: f32,
    /// 0 = fine, 1 = on the very edge: the web build turns this into a buzz rate
    pub edge: f32,
}

pub fn cue(g: &Game) -> Cue {
    // a NaN or infinite state must never reach the speakers (Web Audio refuses non-finite values)
    let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
    let x = fin(g.x);
    let speed = fin(g.speed);
    // x is the car's lateral offset (road edges at about ±1)
    let pan = (-x).clamp(-1.0, 1.0);
    let hz = 220.0 + (speed / crate::game::MAX_SPEED).clamp(0.0, 1.2) * 440.0;
    let edge = ((x.abs() - 0.7) / 0.4).clamp(0.0, 1.0);
    Cue { pan, hz, edge }
}

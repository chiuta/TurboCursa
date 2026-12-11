//! The city remembers you: every city of a stage keeps a small reputation between runs.
//! Cross it without an offence and it rises; commit one there and it falls. A city that
//! trusts you (2 or more) switches its traffic lights to a green wave; a city that has had enough
//! of you (-2 or less) has its police watch the speed limit much more closely.
use crate::game::Game;

pub const MIN: i8 = -3;
pub const MAX: i8 = 3;
/// Cities remembered (the oldest are forgotten first).
pub const CAP: usize = 96;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reputation {
    /// (city key, reputation), most recently visited last
    pub entries: Vec<(u32, i8)>,
}

/// A city is known by the stage it lies on and where on the road it starts.
pub fn key(g: &Game, zone: usize) -> Option<u32> {
    let z = g.city.zones.get(zone)?;
    let h = crate::career::splitmix(g.seed ^ ((g.mode as u64) << 40) ^ ((z.a as u64) << 44));
    Some((h ^ g.track.segs.len() as u64) as u32)
}

impl Reputation {
    pub fn get(&self, key: u32) -> i8 {
        self.entries.iter().find(|e| e.0 == key).map_or(0, |e| e.1)
    }

    pub fn bump(&mut self, key: u32, by: i8) {
        let now = (self.get(key) as i16 + by as i16).clamp(MIN as i16, MAX as i16) as i8;
        self.entries.retain(|e| e.0 != key);
        self.entries.push((key, now));
        if self.entries.len() > CAP {
            self.entries.remove(0);
        }
    }

    /// Gives a fresh game the reputation of each of its cities.
    pub fn apply(&self, g: &mut Game) {
        let rep = (0..g.city.zones.len())
            .map(|i| key(g, i).map_or(0, |k| self.get(k)))
            .collect();
        g.set_city_rep(rep);
    }

    /// Takes in what happened in the cities of a game that has ended; `true` when anything changed.
    pub fn absorb(&mut self, g: &Game) -> bool {
        let before = self.entries.clone();
        for (zone, what) in &g.city_log {
            if let Some(k) = key(g, *zone) {
                self.bump(k, *what);
            }
        }
        before != self.entries
    }

    pub fn encode(&self) -> String {
        let body: Vec<String> = self
            .entries
            .iter()
            .map(|(k, r)| format!("{k:08X}:{r}"))
            .collect();
        format!("TCV1;{}", body.join(","))
    }

    /// Hostile-safe: anything malformed or out of range is dropped.
    pub fn decode(s: &str) -> Reputation {
        let mut rep = Reputation::default();
        let Some(body) = s.trim().strip_prefix("TCV1;") else {
            return rep;
        };
        if body.len() > 4096 {
            return rep;
        }
        for part in body.split(',') {
            let Some((k, r)) = part.split_once(':') else {
                continue;
            };
            if let (Ok(k), Ok(r)) = (u32::from_str_radix(k, 16), r.parse::<i8>()) {
                if (MIN..=MAX).contains(&r) && rep.entries.len() < CAP {
                    rep.entries.retain(|e| e.0 != k);
                    rep.entries.push((k, r));
                }
            }
        }
        rep
    }
}

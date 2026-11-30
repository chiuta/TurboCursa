//! Local leaderboard: the best finished runs of this computer, kept as a small text file
//! (`~/.turbocursa_scores`, one line per run). Nothing is sent anywhere; the file can be copied,
//! printed or merged by hand. Ghosts (`ghost.rs`) hold the replay of the best run of a stage; this
//! file keeps the ranking of several runs per stage.
//!
//! Line format: `TS1 mode seed millis score` (decimal integers, separated by spaces). Lines that
//! do not parse are ignored, so a hand-edited or damaged file never breaks the game.

/// Most entries kept per stage (mode + seed).
pub const PER_STAGE: usize = 10;
/// Most stages kept (oldest-inserted are dropped first when exceeded).
pub const MAX_STAGES: usize = 500;

/// One finished run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// `Mode` index of the run.
    pub mode: u8,
    /// Stage seed.
    pub seed: u64,
    /// Finishing time in milliseconds.
    pub millis: u32,
    /// Score of the run.
    pub score: u32,
}

impl Entry {
    /// Faster time first; equal times: higher score first.
    fn better_than(&self, o: &Entry) -> bool {
        (self.millis, std::cmp::Reverse(self.score)) < (o.millis, std::cmp::Reverse(o.score))
    }
}

/// The leaderboard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    entries: Vec<Entry>,
}

impl Board {
    /// Parse a file; invalid lines are skipped. Applies the per-stage limit.
    pub fn parse(text: &str) -> Board {
        let mut b = Board::default();
        for line in text.lines().take(100_000) {
            let mut it = line.split_whitespace();
            if it.next() != Some("TS1") {
                continue;
            }
            let (Some(m), Some(s), Some(t), Some(c)) = (it.next(), it.next(), it.next(), it.next())
            else {
                continue;
            };
            if it.next().is_some() {
                continue;
            }
            if let (Ok(mode), Ok(seed), Ok(millis), Ok(score)) =
                (m.parse(), s.parse(), t.parse(), c.parse())
            {
                b.add(Entry {
                    mode,
                    seed,
                    millis,
                    score,
                });
            }
        }
        b
    }

    /// Serialise (one line per entry, best first inside each stage).
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            out.push_str(&format!(
                "TS1 {} {} {} {}\n",
                e.mode, e.seed, e.millis, e.score
            ));
        }
        out
    }

    /// Insert a run, keeping only the best [`PER_STAGE`] of its stage. Returns its place (1-based)
    /// in the stage, or `None` if it did not make the list.
    pub fn add(&mut self, e: Entry) -> Option<usize> {
        if e.millis == 0 {
            return None; // a zero time is not a real finish
        }
        let mut stage: Vec<Entry> = self
            .entries
            .iter()
            .copied()
            .filter(|x| x.mode == e.mode && x.seed == e.seed)
            .collect();
        if stage.contains(&e) {
            return stage.iter().position(|x| *x == e).map(|p| p + 1);
        }
        stage.push(e);
        stage.sort_by(|a, b| {
            if a.better_than(b) {
                std::cmp::Ordering::Less
            } else if b.better_than(a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        stage.truncate(PER_STAGE);
        let place = stage.iter().position(|x| *x == e).map(|p| p + 1);
        let first = self
            .entries
            .iter()
            .position(|x| x.mode == e.mode && x.seed == e.seed);
        self.entries
            .retain(|x| !(x.mode == e.mode && x.seed == e.seed));
        let at = first.unwrap_or(self.entries.len()).min(self.entries.len());
        for (i, s) in stage.into_iter().enumerate() {
            self.entries.insert(at + i, s);
        }
        self.limit_stages();
        place
    }

    fn limit_stages(&mut self) {
        let mut seen: Vec<(u8, u64)> = Vec::new();
        for e in &self.entries {
            if !seen.contains(&(e.mode, e.seed)) {
                seen.push((e.mode, e.seed));
            }
        }
        if seen.len() > MAX_STAGES {
            let drop: Vec<(u8, u64)> = seen[..seen.len() - MAX_STAGES].to_vec();
            self.entries.retain(|e| !drop.contains(&(e.mode, e.seed)));
        }
    }

    /// Best runs of a stage, best first.
    pub fn top(&self, mode: u8, seed: u64) -> Vec<Entry> {
        self.entries
            .iter()
            .copied()
            .filter(|e| e.mode == mode && e.seed == seed)
            .collect()
    }

    /// All entries in file order.
    pub fn all(&self) -> &[Entry] {
        &self.entries
    }

    /// Plain-text table of every stage.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let mut last: Option<(u8, u64)> = None;
        let mut n = 0;
        for e in &self.entries {
            if last != Some((e.mode, e.seed)) {
                out.push_str(&format!("mode {} seed {}\n", e.mode, e.seed));
                last = Some((e.mode, e.seed));
                n = 0;
            }
            n += 1;
            out.push_str(&format!(
                "  {n:>2}. {}  score {}\n",
                fmt_time(e.millis),
                e.score
            ));
        }
        out
    }
}

/// `m:ss.mmm`
pub fn fmt_time(millis: u32) -> String {
    format!(
        "{}:{:02}.{:03}",
        millis / 60_000,
        millis / 1000 % 60,
        millis % 1000
    )
}

/// Seconds (as stored in a ghost or the game) to milliseconds, clamped to a sane range.
pub fn millis_of(secs: f32) -> u32 {
    if !secs.is_finite() || secs <= 0.0 {
        return 0;
    }
    (secs * 1000.0).round().min(3_600_000.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(mode: u8, seed: u64, millis: u32, score: u32) -> Entry {
        Entry {
            mode,
            seed,
            millis,
            score,
        }
    }

    #[test]
    fn ranks_by_time_then_score() {
        let mut b = Board::default();
        assert_eq!(b.add(e(0, 1, 60_000, 10)), Some(1));
        assert_eq!(b.add(e(0, 1, 55_000, 5)), Some(1));
        assert_eq!(b.add(e(0, 1, 55_000, 9)), Some(1));
        assert_eq!(b.add(e(0, 1, 70_000, 1)), Some(4));
        let t: Vec<_> = b.top(0, 1).iter().map(|x| (x.millis, x.score)).collect();
        assert_eq!(t, [(55_000, 9), (55_000, 5), (60_000, 10), (70_000, 1)]);
        // another stage is independent
        assert_eq!(b.add(e(1, 1, 80_000, 0)), Some(1));
        assert_eq!(b.top(1, 1).len(), 1);
    }

    #[test]
    fn keeps_only_the_best_ten_per_stage() {
        let mut b = Board::default();
        for i in 0..15u32 {
            b.add(e(0, 7, 100_000 - i * 1000, i));
        }
        assert_eq!(b.top(0, 7).len(), PER_STAGE);
        // a run slower than all ten does not make the list
        assert_eq!(b.add(e(0, 7, 200_000, 0)), None);
        assert_eq!(b.top(0, 7)[0].millis, 86_000);
    }

    #[test]
    fn duplicate_and_zero_time_are_ignored() {
        let mut b = Board::default();
        b.add(e(0, 1, 50_000, 3));
        assert_eq!(b.add(e(0, 1, 50_000, 3)), Some(1));
        assert_eq!(b.top(0, 1).len(), 1);
        assert_eq!(b.add(e(0, 1, 0, 99)), None);
    }

    #[test]
    fn text_round_trip_and_hostile_input() {
        let mut b = Board::default();
        b.add(e(2, 99, 61_234, 4200));
        b.add(e(2, 99, 59_000, 100));
        b.add(e(0, 5, 10_000, 1));
        let again = Board::parse(&b.to_text());
        assert_eq!(again, b);
        let junk = "garbage\nTS1 1 2\nTS1 x y z w\nTS1 0 1 1000 5 extra\nTS1 300 1 1000 5\nTS1 0 1 1000 5\n\0\u{ffff}\n";
        let p = Board::parse(junk);
        assert_eq!(p.all(), [e(0, 1, 1000, 5)]);
        // a huge file of valid lines stays bounded
        let big: String = (0..5000).map(|i| format!("TS1 0 {i} 1000 1\n")).collect();
        let p = Board::parse(&big);
        assert!(p.all().len() <= MAX_STAGES * PER_STAGE);
        assert_eq!(p.all().len(), MAX_STAGES);
    }

    #[test]
    fn formatting() {
        assert_eq!(fmt_time(61_234), "1:01.234");
        assert_eq!(millis_of(61.2344), 61_234);
        assert_eq!(millis_of(f32::NAN), 0);
        assert_eq!(millis_of(-3.0), 0);
        assert_eq!(millis_of(1e9), 3_600_000);
        let mut b = Board::default();
        b.add(e(0, 1, 61_234, 7));
        assert_eq!(b.render(), "mode 0 seed 1\n   1. 1:01.234  score 7\n");
    }
}

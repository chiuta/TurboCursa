//! Verified leaderboard and relay by letter.
//!
//! A *run file* holds one run code (`TCR1;…`) and, on an optional second line, a name.
//! The board replays every run, counts only the ones that really finish, and ranks them per
//! stage by their replayed time – the numbers a player writes down are never trusted.
//! A *letter* (`TCL1;NAME;RUNCODE`) challenges someone to beat that run on the same stage;
//! an answer is another run, accepted only when it is on the same stage, really finishes and
//! really is faster.
use crate::run::{Outcome, Run};

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub run: Run,
    pub outcome: Outcome,
}

/// Names are shown in tables: keep letters, digits, space and a few marks, at most 24 chars.
pub fn clean_name(s: &str) -> String {
    let n: String = s
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        .take(24)
        .collect();
    let n = n.trim().to_string();
    if n.is_empty() {
        "anonymous".into()
    } else {
        n
    }
}

/// Parse a run file: first non-empty line = run code, second = optional name.
pub fn parse_entry(text: &str) -> Option<Entry> {
    let mut it = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let run = Run::decode(it.next()?)?;
    let name = clean_name(it.next().unwrap_or(""));
    let outcome = run.replay();
    Some(Entry { name, run, outcome })
}

/// Rank finished entries: by stage code, then by replayed seconds (ties: higher score).
pub fn rank(mut v: Vec<Entry>) -> Vec<Entry> {
    v.retain(|e| e.outcome.finished);
    v.sort_by(|a, b| {
        a.run
            .stage
            .encode()
            .cmp(&b.run.stage.encode())
            .then(a.outcome.secs.total_cmp(&b.outcome.secs))
            .then(b.outcome.score.cmp(&a.outcome.score))
    });
    v
}

pub fn markdown(v: &[Entry]) -> String {
    let mut s = String::from("# TURBOCURSA leaderboard\n\nEvery row was replayed by the game; times are the replayed ones.\n");
    let mut cur = String::new();
    let mut place = 0;
    for e in v {
        let st = e.run.stage.encode();
        if st != cur {
            cur = st.clone();
            place = 0;
            s += &format!(
                "\n## `{}`\n\n| # | Name | Time (s) | Score |\n|---|------|---------:|------:|\n",
                st
            );
        }
        place += 1;
        s += &format!(
            "| {} | {} | {:.3} | {} |\n",
            place, e.name, e.outcome.secs, e.outcome.score
        );
    }
    if v.is_empty() {
        s += "\nNo verified runs yet.\n";
    }
    s
}

pub fn letter_make(name: &str, run: &Run) -> String {
    format!("TCL1;{};{}", clean_name(name), run.encode())
}

/// Open a letter: the sender's name and their *replayed* run.
pub fn letter_open(text: &str) -> Option<Entry> {
    let t = text.trim();
    let rest = t.strip_prefix("TCL1;")?;
    let (name, code) = rest.split_once(';')?;
    let run = Run::decode(code)?;
    let outcome = run.replay();
    if !outcome.finished {
        return None;
    }
    Some(Entry {
        name: clean_name(name),
        run,
        outcome,
    })
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Won(f32),
    Lost(f32),
    WrongStage,
    NotFinished,
}

/// Judge an answer to a letter.
pub fn letter_answer(letter: &Entry, answer: &Run) -> Verdict {
    if answer.stage.encode() != letter.run.stage.encode() {
        return Verdict::WrongStage;
    }
    let o = answer.replay();
    if !o.finished {
        return Verdict::NotFinished;
    }
    if o.secs < letter.outcome.secs {
        Verdict::Won(letter.outcome.secs - o.secs)
    } else {
        Verdict::Lost(o.secs - letter.outcome.secs)
    }
}

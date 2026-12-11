//! Adversarial audit of the 1.22 features: hostile text into every new parser, hostile numbers
//! into the guides, the odd stages (Descent, Atlas tiles, tunes) under every vehicle class, and a
//! replay that is as long as the format allows.
use turbocursa::board::*;
use turbocursa::cars::CLASS_COUNT;
use turbocursa::codriver::*;
use turbocursa::game::*;
use turbocursa::run::{Run, MAX_STEPS};
use turbocursa::share::StageCode;
use turbocursa::{atlas, partitura, school};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn text(&mut self, n: usize) -> String {
        const BITS: [&str; 24] = [
            "TCR1;",
            "TCL1;",
            "TCS1-",
            ";",
            "-",
            "C4 ",
            "F#3",
            "Bb5",
            "\0",
            "\r\n",
            "é",
            "ß",
            "🚗",
            "\u{202e}",
            "|",
            "<b>",
            "0",
            "9",
            "A",
            "f",
            "Z",
            " ",
            "word:",
            "99999999999999999999",
        ];
        (0..n).map(|_| BITS[(self.next() % 24) as usize]).collect()
    }
}

fn run1() -> String {
    std::fs::read_to_string(format!(
        "{}/leaderboard/runs/ace-showcase-1.tcr",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
    .lines()
    .next()
    .unwrap()
    .to_string()
}

#[test]
fn hostile_text_never_panics_any_new_parser() {
    let mut r = Rng(0xDEADBEEF12345);
    let good = run1();
    for i in 0..3000 {
        let t = r.text(1 + (i % 60));
        let _ = Run::decode(&t);
        let _ = letter_open(&t);
        let _ = parse_entry(&t);
        let _ = partitura::parse_melody(&t);
        let _ = partitura::stage_from_melody(&t);
        let _ = StageCode::from_text(&t);
        let _ = StageCode::decode(&t);
        // a letter built around a mangled run
        let mut m = good.clone().into_bytes();
        let k = (r.next() as usize) % m.len();
        m[k] = b"!;|\0 zZ9"[(r.next() % 8) as usize];
        let m = String::from_utf8_lossy(&m).to_string();
        let _ = letter_open(&format!("TCL1;{t};{m}"));
        let _ = parse_entry(&format!("{m}\n{t}"));
    }
    // enormous inputs are refused quickly, not parsed
    let big = "TCR1;".to_string() + &"A".repeat(3_000_000);
    assert!(Run::decode(&big).is_none());
    assert!(parse_entry(&big).is_none());
    assert!(partitura::parse_melody(&"C4 ".repeat(2_000_000)).len() <= 400);
}

#[test]
fn markdown_of_the_board_cannot_be_broken_by_a_name() {
    let good = run1();
    for name in [
        "a|b\n# pwn",
        "<script>alert(1)</script>",
        "\u{202e}evil",
        "x\r\n| 1 | fake |",
        "",
    ] {
        let e = parse_entry(&format!("{good}\n{name}")).unwrap();
        let md = markdown(&rank(vec![e]));
        // exactly one data row, header and separator: no injected rows or headings
        assert_eq!(
            md.lines().filter(|l| l.starts_with("| ")).count(),
            2,
            "{name:?}\n{md}"
        );
        assert_eq!(
            md.lines().filter(|l| l.starts_with('#')).count(),
            2,
            "{name:?}"
        );
        assert!(!md.contains('<') && !md.contains('\u{202e}'));
    }
}

#[test]
fn guides_survive_hostile_numbers() {
    let mut g = StageCode::descent(5).game();
    let vals = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1e30,
        1e30,
        0.0,
        -0.0,
        1.0,
    ];
    let mut cd = CoDriver::new();
    for p in vals {
        for s in vals {
            for x in vals {
                g.pos = p;
                g.speed = s;
                g.x = x;
                let _ = cd.next(&g);
                let c = turbocursa::ear::cue(&g);
                assert!(
                    c.pan.is_finite() && c.hz.is_finite() && c.edge.is_finite(),
                    "{p} {s} {x}: {c:?}"
                );
                assert!((-1.0..=1.0).contains(&c.pan) && (0.0..=1.0).contains(&c.edge));
                assert!(
                    c.hz >= 100.0 && c.hz <= 800.0,
                    "pitch out of range: {}",
                    c.hz
                );
            }
        }
    }
}

#[test]
fn odd_stages_survive_every_vehicle_class_under_random_play() {
    let mut r = Rng(0x1234_5678_9ABC);
    let mut stages: Vec<(String, StageCode)> = vec![("descent".into(), StageCode::descent(99))];
    for (x, y) in [(0, 0), (-7, 13), (i32::MAX, i32::MIN), (400, 400)] {
        stages.push((format!("atlas {x},{y}"), atlas::tile(x, y)));
    }
    stages.push((
        "tune".into(),
        partitura::stage_from_melody("C2 C7 C2 C7 C2 C7 C2 C7 C2").unwrap(),
    ));
    stages.push((
        "tiny tune".into(),
        partitura::stage_from_melody("C4 C4").unwrap(),
    ));
    for (name, base) in stages {
        // every vehicle class, and every game mode with the odd stage (Endless also with Echo on)
        for class in 0..CLASS_COUNT.max(MODE_COUNT) {
            let mut c = base;
            c.class = (class % CLASS_COUNT) as u8;
            c.mode = (class % MODE_COUNT) as u8;
            let mut g = c.sanitized().game();
            g.set_echo(class % 2 == 0);
            let mut cd = CoDriver::new();
            for _ in 0..900 {
                let b = r.next();
                let inp = Input {
                    left: b & 1 != 0,
                    right: b & 2 != 0,
                    accel: b & 12 != 0,
                    brake: b & 48 == 48,
                    turbo: b & 64 != 0,
                };
                g.update([1.0 / 60.0, 0.05, 0.0, 0.5][(b >> 8) as usize % 4], &inp);
                let _ = cd.next(&g);
                let _ = turbocursa::ear::cue(&g);
                assert!(
                    g.pos.is_finite() && g.x.is_finite() && g.speed.is_finite(),
                    "{name} class {class}"
                );
            }
        }
    }
}

#[test]
fn the_longest_legal_replay_is_cheap_and_repeatable() {
    // the format allows 20 minutes of play: a pull request could ship one, so CI must survive it
    let mut run = Run::new(atlas::tile(1, 1));
    let input = Input {
        left: false,
        right: false,
        accel: true,
        brake: false,
        turbo: true,
    };
    for _ in 0..MAX_STEPS + 10 {
        run.push(&input);
    }
    assert_eq!(run.steps.len(), MAX_STEPS);
    let t = std::time::Instant::now();
    let a = run.replay();
    assert!(
        t.elapsed().as_secs() < 60,
        "replay of the longest run took {:?}",
        t.elapsed()
    );
    assert_eq!(a, run.replay(), "replays must repeat exactly");
    // and the same run survives its own text code
    assert_eq!(Run::decode(&run.encode()).unwrap(), run);
    // grading a run of all-zero steps or no steps is fine
    let empty = Run::new(turbocursa::showcase::stage(1).unwrap());
    assert!(!school::grade(0, &empty).unwrap().pass);
}

#[test]
fn recorded_odd_stages_replay_identically() {
    let mut r = Rng(77);
    for base in [
        StageCode::descent(3),
        atlas::tile(-2, 5),
        partitura::stage_from_melody("C4 D4 E4 G4 E4 D4").unwrap(),
    ] {
        let mut run = Run::new(base);
        let mut g = run.game();
        for _ in 0..1500 {
            let b = r.next();
            let inp = Input {
                left: b & 1 != 0,
                right: b & 2 != 0,
                accel: b & 12 != 0,
                brake: b & 48 == 48,
                turbo: b & 64 != 0,
            };
            g.update(turbocursa::run::DT, &inp);
            run.push(&inp);
        }
        let o = run.replay();
        assert_eq!(o.score, g.score);
        assert_eq!(o.dist, g.pos);
        let back = Run::decode(&run.encode()).unwrap();
        assert_eq!(back.replay(), o);
    }
}

#[test]
fn every_curated_stage_and_the_descent_get_pace_notes() {
    for n in 1..=turbocursa::showcase::COUNT {
        let g = turbocursa::showcase::stage(n).unwrap().game();
        let (mut at, mut calls) = (1, 0);
        while at < g.track.segs.len() {
            match find(&g, at, 400) {
                Some(c) => {
                    calls += 1;
                    at = c.at + 20;
                }
                None => at += 400,
            }
        }
        assert!(calls >= 3, "showcase stage {n} got only {calls} calls");
    }
    let g = StageCode::descent(1).game();
    let (mut at, mut sevs) = (1, Vec::new());
    while at < g.track.segs.len() {
        match find(&g, at, 400) {
            Some(c) => {
                sevs.push(c.sev);
                at = c.at + 20;
            }
            None => at += 400,
        }
    }
    assert!(sevs.len() >= 6, "{sevs:?}");
    // every landscape starts a new zoom: within the first one the bends only get tighter
    assert!(
        sevs[..8].windows(2).all(|w| w[1] <= w[0]),
        "the Descent must tighten: {sevs:?}"
    );
    assert!(sevs[7] < sevs[0], "{sevs:?}");
}

#[test]
fn the_atlas_is_varied_and_collision_free() {
    let mut biomes = std::collections::HashSet::new();
    let mut codes = std::collections::HashSet::new();
    for x in -30..30 {
        for y in -30..30 {
            biomes.insert(atlas::biome(x, y));
            assert!(
                codes.insert(atlas::tile(x, y).encode()),
                "two tiles share a stage code at {x},{y}"
            );
        }
    }
    assert_eq!(
        biomes.len(),
        turbocursa::NB,
        "every landscape must exist somewhere in the world"
    );
}

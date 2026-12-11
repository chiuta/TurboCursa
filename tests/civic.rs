use turbocursa::civic::*;
use turbocursa::game::*;

fn stage() -> Game {
    let mut g = turbocursa::showcase::stage(1).unwrap().game();
    g.set_level(Difficulty::from_index(0));
    g.time = 1e6;
    g
}

/// Drives to the end; `fast` ignores the limit, otherwise the pilot keeps the rules.
fn run(g: &mut Game, fast: bool) {
    let mut ace = turbocursa::ace::Ace::new();
    for _ in 0..60 * 1500 {
        if g.state != State::Playing || g.city_log.len() >= 2 {
            break;
        }
        let i = if fast {
            Input {
                accel: true,
                ..Default::default()
            }
        } else {
            ace.input(g)
        };
        g.update(1.0 / 60.0, &i);
    }
}

#[test]
fn cities_log_how_they_were_crossed_and_reputation_follows() {
    let mut g = stage();
    assert!(!g.city.zones.is_empty(), "the stage has cities");
    run(&mut g, true);
    assert!(
        g.city_log.iter().any(|(_, w)| *w < 0),
        "speeding through a city is remembered: {:?}",
        g.city_log
    );
    let mut rep = Reputation::default();
    assert!(rep.absorb(&g));
    let (zone, _) = g.city_log.iter().find(|(_, w)| *w < 0).unwrap();
    let k = key(&g, *zone).unwrap();
    assert_eq!(rep.get(k), -1);
    rep.bump(k, -1);
    // the next visit is watched: the banner says so and the tolerance is lower
    let mut g2 = stage();
    rep.apply(&mut g2);
    assert_eq!(g2.city_rep[*zone], -2);
    // and a trusted city turns its signals to a green wave
    rep.bump(k, 5);
    assert_eq!(rep.get(k), MAX);
    let mut g3 = stage();
    rep.apply(&mut g3);
    let z = g3.city.zones[*zone];
    let n = g3.track.segs.len();
    let in_zone = |l: &turbocursa::city::Light| {
        let s = (l.z / turbocursa::track::SEG_LEN) as usize % n;
        s >= z.a && s < z.b
    };
    assert!(g3.city.lights.iter().filter(|l| in_zone(l)).all(|l| l.wave));
    assert!(g3
        .city
        .lights
        .iter()
        .filter(|l| in_zone(l) && l.lit)
        .all(|l| (0..40).all(|t| l.state(t as f32) == 0)));
    assert!(g3
        .city
        .lights
        .iter()
        .filter(|l| !in_zone(l))
        .all(|l| !l.wave));
}

#[test]
fn reputation_text_round_trips_is_bounded_and_survives_junk() {
    let mut r = Reputation::default();
    for k in 0..300u32 {
        r.bump(k, if k % 2 == 0 { 1 } else { -1 });
    }
    assert_eq!(r.entries.len(), CAP);
    assert_eq!(r.get(299), -1);
    assert_eq!(r.get(0), 0, "the oldest cities are forgotten");
    assert_eq!(Reputation::decode(&r.encode()), r);
    for junk in [
        "",
        "TCV1;",
        "TCV1;zz:1,,:,FFFFFFFF:99,00000001:-4",
        "TCV2;00000001:1",
        &"TCV1;".repeat(2000),
    ] {
        assert!(Reputation::decode(junk).entries.is_empty(), "{junk:.30}");
    }
    assert_eq!(
        Reputation::decode("TCV1;0000000A:2,0000000A:-3").get(10),
        -3
    );
}

#[test]
fn a_recorded_run_knows_no_reputation() {
    let run = turbocursa::run::Run::new(turbocursa::showcase::stage(1).unwrap());
    assert!(run.game().city_rep.is_empty());
}

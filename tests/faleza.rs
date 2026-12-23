use turbocursa::faleza::*;
use turbocursa::game::Input;
use turbocursa::{H, W};

fn step(f: &mut Faleza, i: Input, enter: bool) {
    f.update(1.0 / 60.0, &i, enter);
}

#[test]
fn a_run_starts_crashes_and_is_saved() {
    let mut f = Faleza::new(7, None);
    step(&mut f, Input::default(), true);
    assert_eq!(f.screen, Screen::Run);
    for _ in 0..6000 {
        step(&mut f, Input::default(), false);
    }
    assert_eq!(f.screen, Screen::Over);
    let s = f.take_save().unwrap();
    let g = Faleza::new(1, Some(&s));
    assert_eq!((g.best, g.bank), (f.best, f.bank));
}

#[test]
fn rows_always_leave_a_free_lane() {
    for seed in 0..50 {
        let mut f = Faleza::new(seed, None);
        f.start();
        step(&mut f, Input::default(), false);
        for t in f.things.iter().filter(|t| {
            !matches!(
                t.kind,
                Kind::Shell | Kind::Ramp | Kind::Magnet | Kind::Shield | Kind::Double
            )
        }) {
            let blocked = f
                .things
                .iter()
                .filter(|o| {
                    o.z == t.z
                        && !matches!(
                            o.kind,
                            Kind::Shell | Kind::Ramp | Kind::Magnet | Kind::Shield | Kind::Double
                        )
                })
                .count();
            assert!(blocked <= 2);
        }
    }
}

/// A simple pilot: the rows must be passable at full speed.
#[test]
fn a_pilot_survives_a_long_run() {
    for seed in 0..20 {
        let mut f = Faleza::new(seed, None);
        f.start();
        let mut press = false;
        for _ in 0..60 * 120 {
            let next = f
                .things
                .iter()
                .filter(|t| {
                    t.z > f.dist
                        && !matches!(
                            t.kind,
                            Kind::Shell | Kind::Ramp | Kind::Magnet | Kind::Shield | Kind::Double
                        )
                })
                .map(|t| t.z)
                .fold(f32::MAX, f32::min);
            let mut i = Input::default();
            let free = (-1..=1).find(|l| {
                !f.things.iter().any(|t| {
                    t.lane == *l
                        && t.z == next
                        && !matches!(
                            t.kind,
                            Kind::Shell | Kind::Ramp | Kind::Magnet | Kind::Shield | Kind::Double
                        )
                })
            });
            press = !press;
            if let (Some(l), true) = (free, press) {
                i.left = l < f.lane;
                i.right = l > f.lane;
            }
            step(&mut f, i, false);
            assert_eq!(f.screen, Screen::Run, "seed {seed} at {} m", f.dist);
        }
    }
}

#[test]
fn hostile_saves_and_frame_times_are_harmless() {
    let mut f = Faleza::new(3, None);
    for s in [
        "",
        "FZ1",
        "FZ1;a;b;c;d;e",
        "FZ1;1;0;999;3;1",
        "FZ1;4294967295;4294967295;10;99;0",
        "FZ1;1;2;3;4;5;6",
    ] {
        f.load(s);
        let mut fb = vec![0u32; W * H];
        f.render(&mut fb);
        assert!(f.rank <= MAX_RANK && f.outfit < OUTFITS);
    }
    f.start();
    for dt in [f32::NAN, f32::INFINITY, -1.0, 100.0] {
        f.update(dt, &Input::default(), false);
    }
    assert!(f.dist.is_finite());
}

#[test]
fn shield_top_table_and_duel() {
    let mut f = Faleza::new(5, Some("FZ1;9;0;0;0;1;3,9,1"));
    assert_eq!(f.top, [9, 3, 1, 0, 0]);
    f.start();
    f.shield = true;
    f.things.clear();
    f.things.push(Thing {
        z: 0.1,
        lane: 0,
        kind: Kind::Van,
    });
    step(&mut f, Input::default(), false);
    assert_eq!((f.screen, f.shield), (Screen::Run, false));

    let mut d = Duel::new(9);
    d.update(1.0 / 60.0, &[Input::default(); 2], true);
    for _ in 0..6000 {
        d.update(1.0 / 60.0, &[Input::default(); 2], false);
    }
    assert!(d.over());
    assert_eq!(d.p[0].score(), d.p[1].score());
    let mut fb = vec![0u32; W * H];
    d.render(&mut fb);
}

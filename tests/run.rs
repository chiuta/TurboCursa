use turbocursa::game::{Input, State};
use turbocursa::run::*;
use turbocursa::showcase;

fn drive(n: usize, steps: usize) -> (Run, turbocursa::game::Game) {
    let mut run = Run::new(showcase::stage(n).unwrap());
    let mut g = run.game();
    let mut s = 0x2545F4914F6CDD1Du64 ^ n as u64;
    let mut held = Input::default();
    for i in 0..steps {
        if g.state != State::Playing {
            break;
        }
        if i % 23 == 0 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            held = Input {
                left: s & 3 == 0,
                right: s & 12 == 0,
                accel: s & 48 != 0,
                brake: s & 960 == 0,
                turbo: s & 7168 == 0,
            };
        }
        g.update(DT, &held);
        run.push(&held);
    }
    (run, g)
}

#[test]
fn replay_reproduces_the_live_run_exactly() {
    for n in [1usize, 5, 9, 12] {
        let (run, g) = drive(n, 60 * 60);
        let a = run.replay();
        let b = Run::decode(&run.encode()).expect("decodes").replay();
        assert_eq!(a, b, "stage {n}");
        assert_eq!(a.score, g.score, "stage {n} score");
        assert_eq!(a.secs.to_bits(), g.elapsed.to_bits(), "stage {n} clock");
        assert_eq!(a.dist.to_bits(), g.pos.to_bits(), "stage {n} distance");
    }
}

#[test]
fn code_round_trips_and_rejects_tampering() {
    let (run, _) = drive(3, 900);
    let code = run.encode();
    assert_eq!(Run::decode(&code), Some(run));
    assert!(
        code.len() < 2000,
        "run-length coding keeps it short: {}",
        code.len()
    );
    let mut bad = code.clone().into_bytes();
    let k = bad.len() / 2;
    bad[k] = if bad[k] == b'A' { b'B' } else { b'A' };
    assert!(Run::decode(&String::from_utf8(bad).unwrap()).is_none());
    for junk in ["", "TCR1", "TCR1;;;", "TCR1;x;A9999999999;00000000"] {
        assert!(Run::decode(junk).is_none());
    }
}

#[test]
fn film_frames_differ_between_shots_and_hide_nothing_of_the_game_state() {
    let (run, _) = drive(1, 600);
    let (w, h) = (320usize, 200usize);
    let mut shots = Vec::new();
    run.replay_with(|g, step| {
        if step == 120 || step == 420 {
            let mut fb = vec![0u32; w * h];
            film_frame(g, step as f32 * DT, &mut fb, w, h);
            assert!(!g.photo, "filming must not touch the game");
            shots.push(fb);
        }
    });
    assert_eq!(shots.len(), 2);
    assert_ne!(shots[0], shots[1]);
    let (dx, dy) = film_camera(1.0);
    assert_eq!((dx, dy), (0.0, 0.0));
    assert!(film_camera(9.0).1 < -300.0);
}
